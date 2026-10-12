//! Grep search command.

use std::io::IsTerminal;
use std::path::PathBuf;

use akuna_core::search::{GrepOptions, GrepSearcher, SearchError, WalkOptions};
use anyhow::Result;
use clap::Args;
use tokio::io::AsyncReadExt;

/// CLI arguments for the `grep` command.
#[derive(Args)]
pub(crate) struct GrepCommand {
    /// Pattern to search for.
    pattern: String,
    /// Files or directories to search; `.` when omitted on a terminal,
    /// stdin when piped.
    paths: Vec<PathBuf>,

    /// Case-insensitive matching.
    #[arg(short, long)]
    ignore_case: bool,
    /// Smart case: case-sensitive unless the pattern has uppercase.
    #[arg(short = 'S', long)]
    smart_case: bool,
    /// Treat the pattern as literal text.
    #[arg(short = 'F', long)]
    fixed_strings: bool,
    /// Require word boundaries around matches.
    #[arg(short, long)]
    word_regexp: bool,

    /// Print line numbers (default: on for terminal output).
    #[arg(short = 'n', long)]
    line_number: bool,
    /// Never print line numbers.
    #[arg(short = 'N', long)]
    no_line_number: bool,
    /// Context lines shown around matches.
    #[arg(short = 'C', long, default_value_t = 0)]
    context: usize,
    /// Context lines shown before matches.
    #[arg(short = 'B', long, default_value_t = 0)]
    before_context: usize,
    /// Context lines shown after matches.
    #[arg(short = 'A', long, default_value_t = 0)]
    after_context: usize,

    /// Glob filter, repeatable; `!` prefix excludes.
    #[arg(short = 'g', long = "glob")]
    globs: Vec<String>,

    /// Include hidden files and directories.
    #[arg(long)]
    hidden: bool,
    /// Disable ignore-file rules.
    #[arg(long)]
    no_ignore: bool,
    /// Follow symbolic links.
    #[arg(long)]
    follow: bool,

    /// Print only paths with matches.
    #[arg(short = 'l', long)]
    files_with_matches: bool,
    /// Print only match counts per file.
    #[arg(short, long)]
    count: bool,
    /// OCR image files before searching them.
    #[arg(long)]
    ocr: bool,
    /// When to color output.
    #[arg(long, value_enum, default_value_t = ColorWhen::Auto)]
    color: ColorWhen,
}

/// When color is emitted.
#[derive(clap::ValueEnum, Clone, Copy)]
enum ColorWhen {
    /// Color when writing to a terminal.
    Auto,
    /// Never color.
    Never,
    /// Always color.
    Always,
}

impl GrepCommand {
    /// Searches the given paths, or stdin, for the pattern.
    pub(crate) async fn run(self) -> Result<()> {
        let options = GrepOptions {
            pattern: self.pattern,
            ignore_case: self.ignore_case,
            smart_case: self.smart_case,
            fixed_strings: self.fixed_strings,
            word_regexp: self.word_regexp,
            line_number: self.line_number
                || (!self.no_line_number && std::io::stdout().is_terminal()),
            context: self.context,
            before_context: self.before_context,
            after_context: self.after_context,
            files_with_matches: self.files_with_matches,
            count: self.count,
            ocr: self.ocr,
            color: match self.color {
                ColorWhen::Always => true,
                ColorWhen::Auto => std::io::stdout().is_terminal(),
                ColorWhen::Never => false,
            },
            heading: std::io::stdout().is_terminal(),
        };
        let walk = WalkOptions {
            globs: self.globs,
            hidden: self.hidden,
            no_ignore: self.no_ignore,
            follow: self.follow,
        };

        let searcher = GrepSearcher::new(&options)?;
        let result = if self.paths.is_empty() {
            if std::io::stdin().is_terminal() {
                let roots = vec![PathBuf::from(".")];
                searcher.search(&walk, &roots, std::io::stdout()).await
            } else {
                let mut bytes = Vec::new();
                tokio::io::stdin().read_to_end(&mut bytes).await?;
                searcher.search_input(&bytes, std::io::stdout()).await
            }
        } else {
            searcher.search(&walk, &self.paths, std::io::stdout()).await
        };
        // A closed pipe (e.g. piping into `head`) ends the search quietly.
        match result {
            Err(SearchError::Io(error))
                if error.kind() == std::io::ErrorKind::BrokenPipe =>
            {
                Ok(())
            }
            other => other.map_err(anyhow::Error::from),
        }
    }
}
