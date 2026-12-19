//! Regex grep over plain and extractable files.

use std::collections::VecDeque;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread::available_parallelism;

use grep_printer::{ColorSpecs, StandardBuilder, SummaryBuilder, SummaryKind};
use grep_regex::{RegexMatcher, RegexMatcherBuilder};
use grep_searcher::{BinaryDetection, Searcher, SearcherBuilder, Sink};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::detection::FileTypeDetector;
use crate::extraction::{ExtractionConfig, extract_bytes, extract_file};
#[cfg(feature = "keyword")]
use crate::indexing::Space;
use crate::search::{SearchError, WalkOptions, walk};

#[cfg(test)]
mod tests;

/// Options for regex grep search over files.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GrepOptions {
    /// Pattern to search for.
    pub pattern: String,
    /// Case-insensitive matching.
    #[serde(default)]
    pub ignore_case: bool,
    /// Smart case: case-sensitive unless the pattern contains uppercase.
    /// Loses to `ignore_case` when both are set.
    #[serde(default)]
    pub smart_case: bool,
    /// Treat the pattern as literal text.
    #[serde(default)]
    pub fixed_strings: bool,
    /// Require word boundaries around matches.
    #[serde(default)]
    pub word_regexp: bool,
    /// Print line numbers.
    #[serde(default)]
    pub line_number: bool,
    /// Context lines shown around matches.
    #[serde(default)]
    pub context: usize,
    /// Context lines shown before matches.
    #[serde(default)]
    pub before_context: usize,
    /// Context lines shown after matches.
    #[serde(default)]
    pub after_context: usize,
    /// Print only file paths with matches.
    #[serde(default)]
    pub files_with_matches: bool,
    /// Print only match counts per file.
    #[serde(default)]
    pub count: bool,
    /// OCR image files before searching them.
    #[serde(default = "enabled")]
    pub ocr: bool,
    /// Emit ripgrep-style ANSI colors (paths, line numbers, matches).
    #[serde(default)]
    pub color: bool,
    /// Group results under a per-file path heading, like rg on a terminal.
    #[serde(default)]
    pub heading: bool,
}

fn enabled() -> bool {
    true
}

impl Default for GrepOptions {
    // Library callers get full capability; the CLI opts OCR out.
    fn default() -> Self {
        Self {
            pattern: String::new(),
            ignore_case: false,
            smart_case: false,
            fixed_strings: false,
            word_regexp: false,
            line_number: false,
            context: 0,
            before_context: 0,
            after_context: 0,
            files_with_matches: false,
            count: false,
            ocr: true,
            color: false,
            heading: false,
        }
    }
}

/// Output shape for matches.
#[derive(Clone, Copy, Debug)]
enum OutputMode {
    /// One line per matching line.
    Lines,
    /// One path per file with matches.
    Paths,
    /// One count per file.
    Counts,
}

/// Regex searcher over plain-text and extractable files.
#[derive(Clone)]
pub struct GrepSearcher {
    matcher: RegexMatcher,
    searcher: Searcher,
    mode: OutputMode,
    ocr: bool,
    color: bool,
    heading: bool,
}

/// One located searchable input.
enum Source<'a> {
    /// Stream the file at this path.
    Path(&'a Path),
    /// Search these bytes.
    Text(&'a [u8]),
}

// Extensions that never need detection: extraction re-detects internally
// and dispatches to the right extractor.
const EXTRACTABLE_EXTENSIONS: [&str; 6] =
    ["pdf", "doc", "docx", "pptx", "epub", "xlsx"];

impl GrepSearcher {
    /// Builds a searcher from options.
    pub fn new(options: &GrepOptions) -> Result<Self, SearchError> {
        let matcher = RegexMatcherBuilder::new()
            .case_insensitive(options.ignore_case)
            .case_smart(options.smart_case)
            .fixed_strings(options.fixed_strings)
            .word(options.word_regexp)
            .build(&options.pattern)?;

        let line_number = options.line_number
            || options.context > 0
            || options.before_context > 0
            || options.after_context > 0;
        let searcher = SearcherBuilder::new()
            .line_number(line_number)
            .before_context(options.before_context.max(options.context))
            .after_context(options.after_context.max(options.context))
            .binary_detection(BinaryDetection::quit(0))
            .build();

        let mode = if options.files_with_matches {
            OutputMode::Paths
        } else if options.count {
            OutputMode::Counts
        } else {
            OutputMode::Lines
        };

        Ok(Self {
            matcher,
            searcher,
            mode,
            ocr: options.ocr,
            color: options.color,
            heading: options.heading,
        })
    }

    /// Searches files under the given roots, printing matches to `output`
    /// in walk order, like rg.
    pub async fn search<W>(
        &self,
        walk_options: &WalkOptions,
        roots: &[PathBuf],
        mut output: W,
    ) -> Result<(), SearchError>
    where
        W: Write,
    {
        let detector = Arc::new(FileTypeDetector::new()?);
        let workers = available_parallelism().map_or(1, |count| count.get());
        let handle = tokio::runtime::Handle::current();

        // Jobs render into their own buffer; the coordinator writes
        // completed buffers in walk order.
        let mut pending: VecDeque<
            tokio::task::JoinHandle<Result<Vec<u8>, SearchError>>,
        > = VecDeque::new();
        let mut wrote_any = false;
        let mut walk_error = None;
        for path in walk(walk_options, roots)? {
            // Keep valid results, including pending workers, on a partial walk.
            let path = match path {
                Ok(path) => path,
                Err(error) => {
                    walk_error.get_or_insert(error);
                    continue;
                }
            };
            while pending.len() >= workers {
                flush_front(
                    &mut pending,
                    &mut output,
                    self.heading,
                    &mut wrote_any,
                )
                .await?;
            }
            let worker = self.clone();
            let detector = Arc::clone(&detector);
            let handle = handle.clone();
            pending.push_back(tokio::task::spawn_blocking(move || {
                let mut rendered = Vec::new();
                worker.search_file(&detector, &handle, &path, &mut rendered)?;
                Ok(rendered)
            }));
        }
        while !pending.is_empty() {
            flush_front(
                &mut pending,
                &mut output,
                self.heading,
                &mut wrote_any,
            )
            .await?;
        }
        walk_error.map_or(Ok(()), Err)
    }

    /// Searches a resolved Space under its configured traversal and OCR policy.
    /// Streams matches directly into the supplied writer, excluding index storage
    /// and symbolic links that resolve outside the Space.
    #[cfg(feature = "keyword")]
    pub(crate) async fn search_space<W>(
        &self,
        space: &Space,
        data_dir: &Path,
        mut output: W,
    ) -> Result<W, SearchError>
    where
        W: Write + Send + 'static,
    {
        let mut worker = self.clone();
        worker.ocr &= space.ocr;
        let space = space.clone();
        let data_dir = data_dir.to_owned();
        let handle = tokio::runtime::Handle::current();
        #[cfg(feature = "indexing")]
        let cached = crate::ml::CACHE_ONLY.try_with(|_| ()).is_ok();
        tokio::task::spawn_blocking(move || {
            let search = || {
                let detector = FileTypeDetector::new()?;
                let walk = space.walker(&space.path, &data_dir)?;
                for entry in crate::search::files(walk) {
                    let entry = entry?;
                    let Some(path) = space.source_file(&entry, &data_dir)?
                    else {
                        continue;
                    };
                    let relative = entry
                        .strip_prefix(&space.path)
                        .map_err(std::io::Error::other)?
                        .to_string_lossy();
                    if crate::indexing::zip_name(&relative)
                        || crate::indexing::name_only(&relative)
                        || crate::indexing::name_only(&path.to_string_lossy())
                    {
                        let file = crate::indexing::open_resolved(&path)?;
                        let inputs = crate::indexing::inputs(
                            &space, file, &path, &relative,
                        )
                        .map_err(std::io::Error::other)?;
                        let mut remaining = crate::indexing::MAX_OUTPUT;
                        for (name, result) in inputs {
                            let Ok((bytes, status)) = result else {
                                continue;
                            };
                            if !status.is_empty() || remaining == 0 {
                                continue;
                            }
                            let member = space.path.join(name);
                            let extracted = handle.block_on(
                                crate::extraction::from_bytes_with_source_path(
                                    &bytes,
                                    Some(&member),
                                    &content_config(worker.ocr),
                                    None,
                                ),
                            );
                            if let Ok(Some(text)) = extracted.map(|r| r.text) {
                                if text.len() > remaining {
                                    break;
                                }
                                remaining -= text.len();
                                worker.print_source(
                                    Some(&member),
                                    Source::Text(text.as_bytes()),
                                    &mut output,
                                )?;
                            }
                        }
                    } else {
                        worker.search_file(
                            &detector,
                            &handle,
                            &path,
                            &mut output,
                        )?;
                    }
                }
                Ok(output)
            };
            #[cfg(feature = "indexing")]
            if cached {
                return crate::ml::CACHE_ONLY.sync_scope((), search);
            }
            search()
        })
        .await?
    }

    /// Searches raw input bytes, printing matches to `output`.
    pub async fn search_input<W>(
        &self,
        bytes: &[u8],
        output: W,
    ) -> Result<(), SearchError>
    where
        W: Write,
    {
        if bytes.is_empty() {
            return Ok(());
        }
        let detected = FileTypeDetector::new()?.identify_bytes(bytes)?;
        let extracted;
        let source = if detected.info().is_text {
            Source::Text(bytes)
        } else {
            let config = content_config(self.ocr);
            extracted = extract_bytes(bytes, &config).await?.text;
            match extracted.as_deref().filter(|text| !text.is_empty()) {
                Some(text) => Source::Text(text.as_bytes()),
                None => return Err(SearchError::NoText),
            }
        };
        // rg prints bare lines for stdin, but labels it for -l/-c summaries.
        let label = match self.mode {
            OutputMode::Lines => None,
            _ => Some(Path::new("(stdin)")),
        };
        self.print_source(label, source, output)
    }

    // Searches one file, dispatching by detected type, and renders the
    // results into the caller's writer.
    fn search_file(
        &self,
        detector: &FileTypeDetector,
        handle: &tokio::runtime::Handle,
        path: &Path,
        output: impl Write,
    ) -> Result<(), SearchError> {
        // Extension rules are cheap; the model only sees binary-looking
        // files with unknown extensions.
        let extension = path
            .extension()
            .and_then(|extension| extension.to_str())
            .map(str::to_ascii_lowercase);
        let is_text = match extension.as_deref() {
            Some(extension)
                if FileTypeDetector::identify_extension(extension)
                    .is_some() =>
            {
                true
            }
            Some(extension) if EXTRACTABLE_EXTENSIONS.contains(&extension) => {
                false
            }
            _ if head_looks_textual(path) => true,
            _ => match detector.identify_file(path) {
                Ok(detected) => detected.info().is_text,
                Err(_) => return Ok(()),
            },
        };

        let extracted;
        let source = if is_text {
            Source::Path(path)
        } else {
            let config = content_config(self.ocr);
            extracted = handle
                .block_on(extract_file(path, &config))
                .ok()
                .and_then(|result| result.text.filter(|text| !text.is_empty()));
            match extracted.as_deref() {
                Some(text) => Source::Text(text.as_bytes()),
                None => return Ok(()),
            }
        };

        self.print_source(Some(path), source, output)
    }

    // Searches one source into the given writer. A label prints the source
    // path with each result, like rg's multi-file output; stdin stays bare.
    fn print_source<W>(
        &self,
        label: Option<&Path>,
        source: Source<'_>,
        writer: W,
    ) -> Result<(), SearchError>
    where
        W: Write,
    {
        let mut searcher = self.searcher.clone();
        let writer = ColorWriter::new(writer, self.color);
        match self.mode {
            OutputMode::Lines => {
                let mut printer = StandardBuilder::new()
                    .heading(self.heading)
                    .color_specs(ColorSpecs::default_with_color())
                    .build(writer);
                let sink = match label {
                    Some(label) => {
                        printer.sink_with_path(self.matcher.clone(), label)
                    }
                    None => printer.sink(self.matcher.clone()),
                };
                search_source(&mut searcher, &self.matcher, source, sink)
            }
            OutputMode::Paths => {
                let mut printer = SummaryBuilder::new()
                    .kind(SummaryKind::PathWithMatch)
                    .color_specs(ColorSpecs::default_with_color())
                    .build(writer);
                let sink = match label {
                    Some(label) => {
                        printer.sink_with_path(self.matcher.clone(), label)
                    }
                    None => printer.sink(self.matcher.clone()),
                };
                search_source(&mut searcher, &self.matcher, source, sink)
            }
            OutputMode::Counts => {
                let mut printer = SummaryBuilder::new()
                    .kind(SummaryKind::Count)
                    .path(true)
                    .color_specs(ColorSpecs::default_with_color())
                    .build(writer);
                let sink = match label {
                    Some(label) => {
                        printer.sink_with_path(self.matcher.clone(), label)
                    }
                    None => printer.sink(self.matcher.clone()),
                };
                search_source(&mut searcher, &self.matcher, source, sink)
            }
        }
    }
}

// Content-only extraction used for searchable text; image OCR is opt-in.
fn content_config(_ocr: bool) -> ExtractionConfig {
    ExtractionConfig {
        return_content: true,
        #[cfg(feature = "ocr")]
        ocr: _ocr.then(crate::ocr::OcrEngineOptions::default),
        ..ExtractionConfig::default()
    }
}

// Cheap text proxy for unknown extensions: a NUL-free UTF-8 head. The
// searcher's binary detection still guards the actual scan.
fn head_looks_textual(path: &Path) -> bool {
    use std::io::Read;

    const HEAD: u64 = 8192;
    let Ok(file) = std::fs::File::open(path) else {
        return false;
    };
    let mut head = Vec::new();
    match file.take(HEAD).read_to_end(&mut head) {
        Ok(_) => !head.contains(&0) && std::str::from_utf8(&head).is_ok(),
        Err(_) => false,
    }
}

// Awaits the oldest job and writes its rendered results, keeping output
// in walk order. Heading mode separates file groups with a blank line.
async fn flush_front<W>(
    pending: &mut VecDeque<
        tokio::task::JoinHandle<Result<Vec<u8>, SearchError>>,
    >,
    output: &mut W,
    heading: bool,
    wrote_any: &mut bool,
) -> Result<(), SearchError>
where
    W: Write,
{
    let Some(handle) = pending.pop_front() else {
        return Ok(());
    };
    let rendered = match handle.await {
        Ok(Ok(rendered)) => rendered,
        Ok(Err(error)) => return Err(error),
        Err(error) => return Err(SearchError::Worker(error)),
    };
    if rendered.is_empty() {
        return Ok(());
    }
    if heading && *wrote_any {
        output.write_all(b"\n")?;
    }
    output.write_all(&rendered)?;
    *wrote_any = true;
    Ok(())
}

// Runs one search over a located source into a prepared sink.
fn search_source<S>(
    searcher: &mut Searcher,
    matcher: &RegexMatcher,
    source: Source<'_>,
    sink: S,
) -> Result<(), SearchError>
where
    S: Sink<Error = std::io::Error>,
{
    match source {
        Source::Path(path) => searcher.search_path(matcher.clone(), path, sink),
        Source::Text(bytes) => {
            searcher.search_slice(matcher.clone(), bytes, sink)
        }
    }
    .map_err(SearchError::from)
}

// ANSI colors over any writer, using ripgrep's default palette.
enum ColorWriter<W: Write> {
    Ansi(termcolor::Ansi<W>),
    Plain(termcolor::NoColor<W>),
}

impl<W: Write> ColorWriter<W> {
    fn new(writer: W, color: bool) -> Self {
        if color {
            Self::Ansi(termcolor::Ansi::new(writer))
        } else {
            Self::Plain(termcolor::NoColor::new(writer))
        }
    }
}

impl<W: Write> Write for ColorWriter<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            ColorWriter::Ansi(writer) => writer.write(buf),
            ColorWriter::Plain(writer) => writer.write(buf),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            ColorWriter::Ansi(writer) => writer.flush(),
            ColorWriter::Plain(writer) => writer.flush(),
        }
    }
}

impl<W: Write> termcolor::WriteColor for ColorWriter<W> {
    fn supports_color(&self) -> bool {
        match self {
            ColorWriter::Ansi(writer) => writer.supports_color(),
            ColorWriter::Plain(writer) => writer.supports_color(),
        }
    }

    fn set_color(
        &mut self,
        spec: &termcolor::ColorSpec,
    ) -> std::io::Result<()> {
        match self {
            ColorWriter::Ansi(writer) => writer.set_color(spec),
            ColorWriter::Plain(writer) => writer.set_color(spec),
        }
    }

    fn reset(&mut self) -> std::io::Result<()> {
        match self {
            ColorWriter::Ansi(writer) => writer.reset(),
            ColorWriter::Plain(writer) => writer.reset(),
        }
    }
}
