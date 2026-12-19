//! Scoped incremental refresh preserving entries when sources cannot be read.

use crate::indexing::archive::{Archive, MAX_ARCHIVE, zip_name};
use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
#[cfg(feature = "indexing")]
use std::sync::Arc;
#[cfg(feature = "indexing")]
use std::time::Duration;

use anyhow::{Context, ensure};
use ignore::{Walk, WalkBuilder};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
#[cfg(feature = "indexing")]
use tokio::runtime::{Handle, RuntimeFlavor};
#[cfg(feature = "indexing")]
use tokio::task::JoinHandle;

#[cfg(feature = "indexing")]
use crate::extraction::{
    ExtractionCache, ExtractionConfig, from_bytes_with_source_path,
};
use crate::indexing::storage::StoredEntry;
use crate::indexing::{Indexer, Result, Space, invalid_request, operation};

/// Work currently in progress. Discovery and extraction are interleaved.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    Serialize,
    Deserialize,
    JsonSchema,
    PartialEq,
    Eq,
)]
#[serde(rename_all = "snake_case")]
pub enum RefreshPhase {
    /// Preparing storage, model state or source watches.
    #[default]
    Preparing,
    /// Visiting the next filesystem entry.
    Discovering,
    /// Reading and processing a source file.
    Indexing,
    /// Committing a coherent batch.
    Publishing,
}

/// Actual counters for the current Space, with no assumed total.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct RefreshProgress {
    /// Active Space, absent before traversal.
    pub space: Option<String>,
    /// Current work.
    pub phase: RefreshPhase,
    /// Directory entries encountered.
    pub visited: usize,
    /// File attempts completed, including unchanged files and failures.
    pub processed: usize,
    /// Completed embedding windows in this Space and preparation or indexing pass.
    /// These can still be pending publication.
    #[serde(default)]
    pub embedded: usize,
    /// New files committed during initial population.
    pub published: usize,
}

/// A source operation that failed without discarding its retained content.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct RefreshFailure {
    /// Source Space.
    pub space: String,
    /// Source path or refresh scope.
    pub path: String,
    /// Human-readable error chain.
    pub message: String,
    /// The scope could not be reconciled, so a later scan is needed.
    #[serde(default)]
    pub incomplete: bool,
}

/// Completed refresh counts, including recoverable per-source failures.
#[derive(Debug, Default, Deserialize, Serialize, JsonSchema)]
pub struct RefreshSummary {
    /// Reconciled ancestor when a member request refreshed its entire ZIP.
    #[serde(skip)]
    pub archive_scope: Option<PathBuf>,
    /// Availability counts for this refresh scope.
    #[serde(flatten)]
    pub sources: crate::indexing::SourceStatus,
    /// Entries whose extracted content or derived representation was updated.
    pub updated: usize,
    /// Entries whose source and processing settings were unchanged.
    pub unchanged: usize,
    /// Entries removed after confirmed absence or a complete traversal.
    pub removed: usize,
    /// Source failures; callers should report an unsuccessful refresh when nonempty.
    pub failures: Vec<RefreshFailure>,
}

impl Space {
    // Bind retained provenance to the source root and traversal policy. This
    // lets a shared snapshot reject legacy or repointed data without live I/O.
    pub(super) fn source_policy(&self) -> Option<String> {
        if !cfg!(any(target_os = "linux", target_vendor = "apple")) {
            return None;
        }
        let mut digest = blake3::Hasher::new();
        digest.update(self.path.as_os_str().as_encoded_bytes());
        digest.update(&[
            0,
            self.follow as u8,
            self.hidden as u8,
            self.no_ignore as u8,
        ]);
        for glob in &self.globs {
            digest.update(glob.as_bytes());
            digest.update(&[0]);
        }
        // v1 also identified builds with ordinary, unanchored file opens.
        Some(format!("anchored-v2-{}", digest.finalize().to_hex()))
    }

    fn extraction_fingerprint(&self) -> String {
        #[cfg(feature = "indexing")]
        const EXTRACTION_POLICY_VERSION: &str = "retained-extraction-v1";
        #[cfg(not(feature = "indexing"))]
        let extraction_fingerprint = String::from("utf8-v1");
        #[cfg(feature = "indexing")]
        let extraction_fingerprint = format!(
            "{}:{EXTRACTION_POLICY_VERSION}:ocr={}",
            env!("CARGO_PKG_VERSION"),
            self.ocr
        );
        let policy =
            self.source_policy().unwrap_or_else(|| "local-only".into());
        format!("{policy}:{extraction_fingerprint}")
    }

    pub(crate) fn source_file(
        &self,
        path: &Path,
        data_dir: &Path,
    ) -> io::Result<Option<PathBuf>> {
        let resolved = path.canonicalize()?;
        if crate::indexing::source::staging(&resolved)
            || (!self.follow && resolved != path)
        {
            return Ok(None);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if resolved.metadata()?.nlink() != 1 {
                return Ok(None);
            }
        }
        Ok((resolved.starts_with(&self.path)
            && !resolved.starts_with(data_dir))
        .then_some(resolved))
    }

    pub(super) fn walk_builder(
        &self,
    ) -> std::result::Result<WalkBuilder, ignore::Error> {
        let mut builder = crate::traversal::walk_builder(
            &self.path,
            &self.globs,
            self.no_ignore,
        )?;
        builder
            .hidden(!self.hidden)
            .follow_links(self.follow)
            .require_git(false);
        Ok(builder)
    }

    // Always walk from the root so targeted operations obey ancestor rules.
    pub(crate) fn walker(
        &self,
        target: &Path,
        data_dir: &Path,
    ) -> std::result::Result<Walk, ignore::Error> {
        let mut builder = self.walk_builder()?;
        // A positive member glob must not prune its container as a regular file.
        if self.globs.iter().any(|g| !g.starts_with('!')) {
            let mut rules = ignore::overrides::OverrideBuilder::new(&self.path);
            rules.add("*.[zZ][iI][pP]")?;
            for glob in &self.globs {
                rules.add(glob)?;
            }
            builder.overrides(rules.build()?);
        }
        let excluded = data_dir.to_owned();
        let include_hidden = self.hidden;
        let follow = self.follow;
        let space_root = self.path.clone();
        let selected = target.to_owned();
        builder.filter_entry(move |entry| {
            if entry.path().starts_with(&excluded)
                || (entry.file_type().is_some_and(|kind| kind.is_file())
                    && crate::indexing::source::staging(entry.path()))
            {
                return false;
            }
            if follow
                && fs::canonicalize(entry.path()).is_ok_and(|path| {
                    !path.starts_with(&space_root)
                        || path.starts_with(&excluded)
                })
            {
                return false;
            }
            if !entry.path().starts_with(&selected)
                && !selected.starts_with(entry.path())
            {
                return false;
            }
            if include_hidden {
                return true;
            }
            entry
                .path()
                .strip_prefix(&space_root)
                .is_ok_and(|relative| !has_hidden_component(relative))
        });
        Ok(builder.build())
    }
}

#[cfg(feature = "indexing")]
tokio::task_local! {
    // A search lent the owner by a scan must not start a second publication.
    pub(super) static OBSERVING: Arc<crate::config::AppConfig>;
}

impl Indexer {
    /// Refreshes all Spaces, one Space, or one relative file/directory within a Space.
    /// Source failures preserve previous entries and are returned in the summary.
    /// With only `keyword`, accepts NUL-free UTF-8 and rejects model-backed writes.
    pub async fn refresh(
        &mut self,
        space: Option<&str>,
        path: Option<&Path>,
    ) -> Result<RefreshSummary> {
        self.scan(space, path, false, async |_, _| {}).await
    }

    /// Reports progress and lends the owner between files and embedding
    /// batches. Cold scans publish growing batches. Reindexing keeps the
    /// previous result until completion. A callback mutation invalidates
    /// the scan. On multithreaded Tokio, enable the time driver to admit
    /// reads during extraction and multi-batch embedding.
    pub async fn refresh_with_progress(
        &mut self,
        space: Option<&str>,
        path: Option<&Path>,
        observe: impl AsyncFnMut(&mut Self, &RefreshProgress),
    ) -> Result<RefreshSummary> {
        self.scan(space, path, true, observe).await
    }

    pub(super) async fn checkpoint(
        &mut self,
        state: &RefreshProgress,
        observe: &mut impl AsyncFnMut(&mut Self, &RefreshProgress),
    ) -> Result<()> {
        self.check_cancelled()?;
        let generation = self.store.generation;
        #[cfg(feature = "indexing")]
        OBSERVING
            .scope(self.config.clone(), observe(self, state))
            .await;
        #[cfg(not(feature = "indexing"))]
        observe(self, state).await;
        if self.store.generation != generation {
            return Err(operation(anyhow::anyhow!(
                "index changed during refresh, rescan required"
            )));
        }
        self.check_cancelled()
    }

    async fn scan(
        &mut self,
        space: Option<&str>,
        path: Option<&Path>,
        incremental: bool,
        mut observe: impl AsyncFnMut(&mut Self, &RefreshProgress),
    ) -> Result<RefreshSummary> {
        ensure_scope(space, path).map_err(invalid_request)?;
        self.check_cancelled()?;
        let spaces = self.selected_spaces(space)?.to_vec();
        #[cfg(not(feature = "indexing"))]
        self.require_keyword_store()?;
        self.store.repair_if_needed().map_err(operation)?;
        #[cfg(feature = "indexing")]
        let selected = spaces
            .iter()
            .map(|s| s.name.clone())
            .collect::<BTreeSet<_>>();
        #[cfg(feature = "indexing")]
        self.ensure_embeddings_current(&selected, incremental, &mut observe)
            .await?;
        let retained = self.store.retained(space).map_err(operation)?;

        let mut state = RefreshProgress::default();
        let data_dir = self.data_dir().to_owned();
        let mut embedding = None;
        let mut upserts = Vec::new();
        let mut deletions = Vec::new();
        let mut summary = RefreshSummary::default();
        let mut stale = BTreeSet::new();
        let mut failed = BTreeSet::new();

        for source in spaces {
            let extraction_fingerprint = source.extraction_fingerprint();
            let cold = incremental
                && path.is_none()
                && !retained.iter().any(|r| r.space == source.name);
            // New paths in a warm scan may be renames of retained paths.
            // Publish them only with the corresponding deletions.
            let mut next_batch = if cold { 64 } else { usize::MAX };
            let first = upserts.len();
            let mut batch = ExtractionBatch {
                #[cfg(feature = "indexing")]
                progress: incremental,
                ..Default::default()
            };
            state = RefreshProgress {
                space: Some(source.name.clone()),
                phase: RefreshPhase::Discovering,
                ..Default::default()
            };
            self.checkpoint(&state, &mut observe).await?;
            let mut scope = path.unwrap_or_else(|| Path::new(""));
            // A targeted member refresh reconciles its containing archive.
            for parent in scope.ancestors().skip(1) {
                if parent.to_str().is_some_and(zip_name)
                    && source
                        .path
                        .join(parent)
                        .symlink_metadata()
                        .is_ok_and(|m| m.is_file())
                {
                    summary.archive_scope = Some(parent.to_owned());
                    scope = parent;
                    break;
                }
            }
            let target = source.path.join(scope);
            // Even a confirmed missing target cannot imply deletion if its Space root is unavailable.
            let root = source.path.canonicalize().and_then(|resolved| {
                if resolved != source.path {
                    return Err(io::Error::other(
                        "Space root changed; reload configuration",
                    ));
                }
                fs::metadata(resolved)
            });
            match root {
                Ok(metadata) if metadata.is_dir() => {}
                Ok(_) => {
                    record_failure(
                        &mut summary,
                        true,
                        &source,
                        &source.path,
                        "Space root is not a directory".into(),
                    );
                    continue;
                }
                Err(error) => {
                    record_failure(
                        &mut summary,
                        true,
                        &source,
                        &source.path,
                        error.to_string(),
                    );
                    continue;
                }
            }

            let target_metadata = match fs::symlink_metadata(&target) {
                Ok(metadata) => metadata,
                Err(error)
                    if error.kind() == io::ErrorKind::NotFound
                        && !scope.as_os_str().is_empty() =>
                {
                    let relative =
                        normalize_relative(scope).map_err(operation)?;
                    deletions.extend(
                        retained
                            .iter()
                            .filter(|entry| {
                                entry.space == source.name
                                    && in_scope(&entry.path, &relative)
                            })
                            .map(|entry| {
                                (entry.space.clone(), entry.path.clone())
                            }),
                    );
                    continue;
                }
                Err(error) => {
                    record_failure(
                        &mut summary,
                        true,
                        &source,
                        &target,
                        error.to_string(),
                    );
                    continue;
                }
            };
            let scope_name = normalize_relative(scope).map_err(operation)?;
            let mut seen = BTreeSet::new();
            let mut complete = true;
            let entries = source
                .walker(&target, &data_dir)
                .map_err(|error| operation(error.into()))?;
            // An explicitly targeted symlink obeys the same default as discovered symlinks.
            let skip_target =
                target_metadata.file_type().is_symlink() && !source.follow;
            if !skip_target {
                for entry in entries {
                    state.visited += 1;
                    state.phase = RefreshPhase::Discovering;
                    self.checkpoint(&state, &mut observe).await?;
                    let entry = match entry {
                        Ok(entry) => entry,
                        Err(error) => {
                            complete = false;
                            record_failure(
                                &mut summary,
                                true,
                                &source,
                                &target,
                                error.to_string(),
                            );
                            continue;
                        }
                    };
                    if let Some(error) = entry.error() {
                        complete = false;
                        record_failure(
                            &mut summary,
                            true,
                            &source,
                            entry.path(),
                            error.to_string(),
                        );
                    }
                    if !entry.file_type().is_some_and(|kind| kind.is_file()) {
                        continue;
                    }
                    let resolved =
                        match source.source_file(entry.path(), &data_dir) {
                            Ok(Some(path)) => path,
                            Ok(None) => continue,
                            Err(error) => {
                                complete = false;
                                record_failure(
                                    &mut summary,
                                    true,
                                    &source,
                                    entry.path(),
                                    error.to_string(),
                                );
                                continue;
                            }
                        };
                    let relative_path = entry
                        .path()
                        .strip_prefix(&source.path)
                        .map_err(|error| operation(error.into()))?;
                    let relative = match normalize_relative(relative_path) {
                        Ok(relative) => relative,
                        Err(error) => {
                            complete = false;
                            record_failure(
                                &mut summary,
                                true,
                                &source,
                                entry.path(),
                                error.to_string(),
                            );
                            continue;
                        }
                    };
                    state.phase = RefreshPhase::Indexing;
                    self.checkpoint(&state, &mut observe).await?;
                    if embedding.is_none() {
                        embedding = Some(self.embedding_fingerprint().await?);
                    }
                    let fingerprint = embedding
                        .as_deref()
                        .context("embedding fingerprint was not initialized")
                        .map_err(operation)?;
                    // Never introduce even a filename when the checked open
                    // rejects a swapped ancestor, symlink or hard link.
                    let file =
                        crate::indexing::source::open_resolved(&resolved);
                    let opened = file.is_ok();
                    let result =
                        file.context("could not open source").and_then(
                            |file| inputs(&source, file, &resolved, &relative),
                        );
                    let inputs = match result {
                        Ok(inputs) => inputs,
                        Err(error) => {
                            // A corrupt replacement says nothing about the old subtree.
                            for old in retained.iter().filter(|old| {
                                old.space == source.name
                                    && in_scope(&old.path, &relative)
                            }) {
                                seen.insert(old.path.clone());
                            }
                            let existing = seen.contains(&relative);
                            record_failure(
                                &mut summary,
                                false,
                                &source,
                                entry.path(),
                                format!("{error:#}"),
                            );
                            if !opened
                                || existing
                                || source
                                    .walk_builder()
                                    .map_err(|e| operation(e.into()))?
                                    .build_matchers()
                                    .pop()
                                    .is_some_and(|mut m| {
                                        m.matched(&relative, false).is_ignore()
                                    })
                            {
                                continue;
                            }
                            vec![(relative.clone(), Ok((Vec::new(), "failed")))]
                        }
                    };
                    let previous = |name: &str| {
                        retained
                            .binary_search_by(|item| {
                                (&item.space, item.path.as_str())
                                    .cmp(&(&source.name, name))
                            })
                            .ok()
                            .map(|i| &retained[i])
                    };
                    let archive = zip_name(&relative);
                    let mut inputs = inputs;
                    let mut reserved: usize = 0;
                    if archive {
                        self.extract_batch(
                            &mut batch,
                            &source,
                            &mut state,
                            &mut observe,
                            &mut summary,
                            &mut upserts,
                        )
                        .await?;
                        // Reserve last-good bodies up front. A later sibling can fail
                        // after earlier replacements have already used their budget.
                        // Settle existing bodies before any new or previously limited member.
                        inputs.sort_by_cached_key(|(name, _)| {
                            previous(name)
                                .is_none_or(|old| old.output_bytes == 0)
                        });
                        reserved = inputs
                            .iter()
                            .filter_map(|(name, _)| previous(name))
                            .map(|old| old.output_bytes)
                            .sum();
                        batch.remaining = Some(
                            crate::indexing::archive::MAX_OUTPUT
                                .saturating_sub(reserved),
                        );
                    }
                    let mut inputs = std::collections::VecDeque::from(inputs);
                    while let Some((name, content)) = inputs.pop_front() {
                        seen.insert(name.clone());
                        let prior = previous(&name);
                        let held = prior.map_or(0, |old| old.output_bytes);
                        let later_reservations = reserved.saturating_sub(held);
                        reserved = later_reservations;
                        let (bytes, mut reason) = match content {
                            Ok(data) => data,
                            Err(error) => {
                                record_failure(
                                    &mut summary,
                                    false,
                                    &source,
                                    &source.path.join(&name),
                                    error.to_string(),
                                );
                                if prior.is_some() {
                                    continue;
                                }
                                (Vec::new(), "failed")
                            }
                        };
                        if name != relative
                            && reason.is_empty()
                            && batch.remaining == Some(0)
                            && prior.is_none_or(|old| old.output_bytes == 0)
                        {
                            reason = OUTPUT_LIMIT;
                        }
                        let source_hash =
                            blake3::hash(&bytes).to_hex().to_string();
                        // Reconsider an overflow only when its input or available budget changed.
                        let cached_limit = prior.is_some_and(|old| {
                            old.status == OUTPUT_LIMIT
                                && batch.files.is_empty()
                                && batch.remaining.is_some_and(|n| {
                                    old.extraction_fingerprint
                                        == format!(
                                            "{extraction_fingerprint}:limit={n}"
                                        )
                                })
                        });
                        if let Some(old) = prior
                            && old.source_hash == source_hash
                            && old.embedding_fingerprint == fingerprint
                            && (cached_limit
                                || !cfg!(feature = "indexing")
                                || old.extraction_fingerprint
                                    == extraction_fingerprint)
                            && !matches!(
                                old.status.as_str(),
                                "stale" | "failed"
                            )
                            && (reason.is_empty() || old.status == reason)
                            && (old.status != OUTPUT_LIMIT
                                || cached_limit
                                || reason == OUTPUT_LIMIT)
                        {
                            if cached_limit {
                                batch.remaining = Some(0);
                            }
                            summary.sources.record(&old.status, 1);
                            summary.unchanged += 1;
                            state.processed += 1;
                            continue;
                        }
                        self.check_cancelled()?;
                        // A growing replacement may need space freed by a later
                        // shrinking sibling. Retry only those inputs, before embedding.
                        let retry = (later_reservations > 0
                            && reason.is_empty())
                        .then(|| (name.clone(), Ok((bytes.clone(), reason))));
                        batch.defer_overflow = retry.is_some();
                        batch.files.push(Input {
                            #[cfg(feature = "indexing")]
                            path: if name == relative {
                                resolved.clone()
                            } else {
                                source.path.join(&name)
                            },
                            prior: prior.map(|old| old.output_bytes),
                            bytes,
                            entry: StoredEntry {
                                status: reason.to_owned(),
                                space: source.name.clone(),
                                path: name,
                                source_hash,
                                extraction_fingerprint: extraction_fingerprint
                                    .clone(),
                                embedding_fingerprint: fingerprint.to_owned(),
                                text: String::new(),
                                extraction_json: String::new(),
                                chunks: Vec::new(),
                            },
                        });
                        // Charge in member order before consulting the next cache entry.
                        if archive || batch.files.len() >= batch.capacity() {
                            self.extract_batch(
                                &mut batch,
                                &source,
                                &mut state,
                                &mut observe,
                                &mut summary,
                                &mut upserts,
                            )
                            .await?;
                            if batch.deferred {
                                inputs.push_back(
                                    retry.expect("deferred member has input"),
                                );
                                batch.deferred = false;
                            }
                        }
                    }
                    batch.remaining = None;
                    if upserts.len() - first >= next_batch {
                        state.phase = RefreshPhase::Publishing;
                        self.checkpoint(&state, &mut observe).await?;
                        self.store
                            .commit(&upserts[first..], &[])
                            .map_err(operation)?;
                        state.published += upserts.len() - first;
                        upserts.truncate(first);
                        next_batch = next_batch.saturating_mul(2);
                    }
                }
            }
            self.extract_batch(
                &mut batch,
                &source,
                &mut state,
                &mut observe,
                &mut summary,
                &mut upserts,
            )
            .await?;
            if cold && upserts.len() > first {
                state.phase = RefreshPhase::Publishing;
                self.checkpoint(&state, &mut observe).await?;
                self.store
                    .commit(&upserts[first..], &[])
                    .map_err(operation)?;
                state.published += upserts.len() - first;
                upserts.truncate(first);
            }
            if complete {
                deletions.extend(
                    retained
                        .iter()
                        .filter(|entry| {
                            entry.space == source.name
                                && in_scope(&entry.path, &scope_name)
                                && !seen.contains(&entry.path)
                        })
                        .map(|entry| (entry.space.clone(), entry.path.clone())),
                );
            }
        }
        for failure in &summary.failures {
            let source = self.require_space(&failure.space)?;
            if let Ok(path) =
                Path::new(&failure.path).strip_prefix(&source.path)
            {
                let scope = normalize_relative(path).map_err(operation)?;
                for old in retained.iter().filter(|old| {
                    old.space == failure.space && in_scope(&old.path, &scope)
                }) {
                    let key = (old.space.clone(), old.path.clone());
                    if old.status == "failed" {
                        failed.insert(key);
                    } else {
                        stale.insert(key);
                    }
                }
            }
        }
        let stale = stale.into_iter().collect::<Vec<_>>();
        summary.sources.failed += failed.len();
        summary.sources.stale = stale.len();
        deletions.sort();
        deletions.dedup();
        summary.removed = deletions.len();
        state.phase = RefreshPhase::Publishing;
        self.checkpoint(&state, &mut observe).await?;
        self.store
            .commit_scan(&upserts, &deletions, &stale)
            .map_err(operation)?;
        Ok(summary)
    }

    // Only the owner runs callbacks. Always join an in-flight batch, even
    // after cancellation or a callback that invalidates the staged scan.
    #[cfg(feature = "indexing")]
    pub(super) async fn await_batch<T>(
        &mut self,
        mut job: JoinHandle<T>,
        monitor: bool,
        state: &RefreshProgress,
        observe: &mut impl AsyncFnMut(&mut Self, &RefreshProgress),
    ) -> Result<T> {
        let mut status = Ok(());
        loop {
            tokio::select! {
                biased;
                result = &mut job => {
                    let output = result.map_err(|error| operation(error.into()))?;
                    status?;
                    return Ok(output);
                }
                () = async { tokio::time::sleep(Duration::from_millis(20)).await }, if monitor && status.is_ok() => {
                    status = self.checkpoint(state, observe).await;
                }
            }
        }
    }

    async fn extract_batch(
        &mut self,
        batch: &mut ExtractionBatch,
        source: &Space,
        state: &mut RefreshProgress,
        observe: &mut impl AsyncFnMut(&mut Self, &RefreshProgress),
        summary: &mut RefreshSummary,
        upserts: &mut Vec<StoredEntry>,
    ) -> Result<()> {
        if batch.files.is_empty() {
            return Ok(());
        }
        state.phase = RefreshPhase::Indexing;
        self.check_cancelled()?;
        let fallback = batch
            .files
            .iter()
            .map(|input| {
                (
                    input.prior.unwrap_or_default(),
                    input.prior.is_none().then(|| input.entry.clone()),
                )
            })
            .collect::<Vec<_>>();
        let mut results = Vec::new();
        #[cfg(feature = "indexing")]
        if batch.capacity() > 1 {
            // Only immutable source bytes leave the owner. Join every task before
            // returning, including after cancellation or a callback mutation.
            let cached = crate::ml::CACHE_ONLY.try_with(|_| ()).is_ok();
            let mut jobs = Vec::new();
            for input in batch.files.drain(..) {
                let cache = batch.cache.clone();
                let ocr = source.ocr;
                jobs.push(tokio::spawn(async move {
                    let extract = input.extract(ocr, &cache);
                    if cached {
                        crate::indexing::cached_models_only(extract).await
                    } else {
                        extract.await
                    }
                }));
            }
            let mut status = Ok(());
            for job in jobs {
                match self
                    .await_batch(
                        job,
                        batch.progress && status.is_ok(),
                        state,
                        observe,
                    )
                    .await
                {
                    Ok(output) => results.push(output),
                    Err(error) => status = Err(error),
                }
            }
            status?;
        }
        for input in batch.files.drain(..) {
            #[cfg(feature = "indexing")]
            results.push(input.extract(source.ocr, &batch.cache).await);
            #[cfg(not(feature = "indexing"))]
            results.push(input.keyword());
        }
        for ((relative, result), (reserved, fallback)) in
            results.into_iter().zip(fallback)
        {
            let mut result = match (result, fallback) {
                (Err(error), Some(mut entry)) => {
                    record_failure(
                        summary,
                        false,
                        source,
                        &source.path.join(&relative),
                        format!("{error:#}"),
                    );
                    entry.status = "failed".into();
                    entry.extraction_json = "{}".into();
                    entry.chunks = crate::indexing::search::keyword_chunks("");
                    Ok(entry)
                }
                (result, _) => result,
            };
            let before = batch.remaining;
            if let (Ok(entry), Some(remaining)) =
                (&mut result, &mut batch.remaining)
            {
                *remaining += reserved;
                let size = if entry.status.is_empty() {
                    entry.text.len() + entry.extraction_json.len()
                } else {
                    0
                };
                if size > *remaining {
                    if batch.defer_overflow {
                        batch.remaining = before;
                        batch.deferred = true;
                        continue;
                    }
                    if *remaining > 0 {
                        entry
                            .extraction_fingerprint
                            .push_str(&format!(":limit={remaining}"));
                    }
                    *remaining = 0;
                    entry.text = String::new();
                    entry.extraction_json = "{}".into();
                    entry.status = OUTPUT_LIMIT.into();
                    entry.chunks = crate::indexing::search::keyword_chunks("");
                } else {
                    *remaining -= size;
                }
            }
            self.checkpoint(state, observe).await?;
            #[cfg(feature = "indexing")]
            let result = match result {
                Ok(mut entry) => self
                    .build_chunks(
                        &entry.text,
                        &entry.path,
                        batch.progress,
                        state,
                        observe,
                    )
                    .await?
                    .map(|chunks| {
                        entry.chunks = chunks;
                        entry
                    }),
                Err(error) => Err(error),
            };
            match result {
                Ok(entry) => {
                    summary.sources.record(&entry.status, 1);
                    summary.updated += 1;
                    upserts.push(entry);
                }
                Err(error) => {
                    batch.remaining = before;
                    record_failure(
                        summary,
                        false,
                        source,
                        &source.path.join(relative),
                        format!("{error:#}"),
                    );
                }
            }
            state.processed += 1;
        }
        Ok(())
    }
}

const OUTPUT_LIMIT: &str = "archive extraction limit";

#[derive(Default)]
struct ExtractionBatch {
    remaining: Option<usize>,
    defer_overflow: bool,
    deferred: bool,
    files: Vec<Input>,
    #[cfg(feature = "indexing")]
    cache: Arc<ExtractionCache>,
    #[cfg(feature = "indexing")]
    progress: bool,
}

#[cfg(feature = "indexing")]
pub(super) fn multi_threaded() -> bool {
    Handle::try_current()
        .is_ok_and(|h| h.runtime_flavor() == RuntimeFlavor::MultiThread)
}

impl ExtractionBatch {
    fn capacity(&self) -> usize {
        #[cfg(feature = "indexing")]
        if multi_threaded() {
            return 2;
        }
        1
    }
}

struct Input {
    prior: Option<usize>,
    #[cfg(feature = "indexing")]
    path: PathBuf,
    bytes: Vec<u8>,
    entry: StoredEntry,
}

impl Input {
    #[cfg(not(feature = "indexing"))]
    fn keyword(self) -> (String, anyhow::Result<StoredEntry>) {
        let Self {
            bytes, mut entry, ..
        } = self;
        let relative = entry.path.clone();
        let result = (|| {
            let text = if !entry.status.is_empty() {
                String::new()
            } else if !entry.path.to_ascii_lowercase().ends_with(".txt")
                && (bytes.contains(&0) || std::str::from_utf8(&bytes).is_err())
            {
                entry.status = "binary in keyword-only build".into();
                String::new()
            } else {
                String::from_utf8(bytes)
                .context("keyword indexing requires UTF-8 text, enable `indexing` for document extraction")?
            };
            ensure!(
                !text.contains('\0'),
                "binary content requires the `indexing` feature"
            );
            let chunks = crate::indexing::search::keyword_chunks(&text);
            let json =
                serde_json::to_string(&serde_json::json!({"text": text}))?;
            entry.text = text;
            entry.extraction_json = json;
            entry.chunks = chunks;
            Ok(entry)
        })();
        (relative, result)
    }

    #[cfg(feature = "indexing")]
    async fn extract(
        self,
        ocr: bool,
        cache: &ExtractionCache,
    ) -> (String, anyhow::Result<StoredEntry>) {
        let Self {
            path,
            bytes,
            mut entry,
            ..
        } = self;
        let relative = entry.path.clone();
        let result = async {
            let options = ExtractionConfig {
                return_metadata: true,
                return_content: true,
                return_parts: true,
                ocr: ocr.then(Default::default),
            };
            if !entry.status.is_empty() {
                entry.extraction_json = "{}".into();
                return Ok(entry);
            }
            // Reject damaged PNGs even when recognition is disabled.
            if !ocr && bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
                image::ImageReader::with_format(
                    std::io::Cursor::new(&bytes),
                    image::ImageFormat::Png,
                )
                .into_dimensions()
                .context("invalid PNG header")?;
            }
            if bytes.is_empty() {
                ensure!(!document_name(&relative), "empty document package");
                entry.extraction_json = "{}".into();
                return Ok(entry);
            }
            let extracted = match from_bytes_with_source_path(
                &bytes,
                Some(&path),
                &options,
                Some((&entry.source_hash, cache)),
            )
            .await
            {
                Ok(result) => result,
                Err(crate::extraction::FileExtractionError::UnsupportedFileType { metadata }) => {
                    ensure!(!document_name(&relative), "invalid or unsupported document package");
                    entry.status = match metadata.mime_type.as_str() {
                        "image/png" | "image/jpeg" | "image/heic" | "image/heif" | "image/webp" if !ocr => "OCR disabled",
                        "application/octet-stream" => "unrecognized binary",
                        _ => "unsupported format",
                    }.into();
                    entry.extraction_json = "{}".into();
                    return Ok(entry);
                }
                Err(error) => return Err(anyhow::Error::new(error).context("could not extract file")),
            };
            if extracted.text.as_deref().is_none_or(str::is_empty) {
                entry.status = "no extracted text".into();
            }
            entry.extraction_json = serde_json::to_string(&extracted)?;
            entry.text = extracted.text.unwrap_or_default();
            Ok(entry)
        }
        .await;
        (relative, result)
    }
}

fn document_name(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, ext)| {
        matches!(
            ext.to_ascii_lowercase().as_str(),
            "xlsx" | "docx" | "pptx" | "epub"
        )
    })
}

pub(crate) fn name_only(path: &str) -> bool {
    let name = path.to_ascii_lowercase();
    name.ends_with(".pfx") || name.ends_with(".p12")
}

// The normal reader still owns original downloads. Never send a credential
// container to detection, OCR, or a content model.
type SourceInput = (String, io::Result<(Vec<u8>, &'static str)>);

pub(crate) fn inputs(
    space: &Space,
    mut file: fs::File,
    path: &Path,
    name: &str,
) -> anyhow::Result<Vec<SourceInput>> {
    if name_only(name) || path.to_str().is_some_and(name_only) {
        return Ok(vec![(name.to_owned(), Ok((Vec::new(), "name only")))]);
    }
    let mut bytes = Vec::new();
    if !zip_name(name) {
        file.read_to_end(&mut bytes)
            .context("could not read source")?;
        return Ok(vec![(name.to_owned(), Ok((bytes, "")))]);
    }
    let mut matcher = space
        .walk_builder()?
        .build_matchers()
        .pop()
        .context("missing matcher")?;
    let (matched, error) = matcher.matched_with_errors(Path::new(name), true);
    if let Some(error) = error {
        return Err(error.into());
    }
    if matched.is_ignore() {
        return Ok(Vec::new());
    }
    file.take(MAX_ARCHIVE + 1).read_to_end(&mut bytes)?;
    let (file_match, error) =
        matcher.matched_with_errors(Path::new(name), false);
    if let Some(error) = error {
        return Err(error.into());
    }
    if crate::package::open(&bytes)
        .is_ok_and(|zip| crate::package::document(&zip))
    {
        return Ok(if file_match.is_ignore() {
            Vec::new()
        } else {
            vec![(name.to_owned(), Ok((bytes, "")))]
        });
    }
    let mut archive = Archive::open(space, name, &bytes)?;
    let mut result = Vec::new();
    for member in archive.files.keys().cloned().collect::<Vec<_>>() {
        let (content, status) = if name_only(&member) {
            (Vec::new(), "name only")
        } else if zip_name(&member) {
            (Vec::new(), "nested ZIP")
        } else {
            match archive.read(&member) {
                Ok(bytes) if crate::package::nested(&bytes) => {
                    if document_name(&member) {
                        result.push((
                            member,
                            Err(io::Error::new(
                                io::ErrorKind::InvalidData,
                                "damaged document package",
                            )),
                        ));
                        continue;
                    }
                    (Vec::new(), "nested ZIP")
                }
                Ok(bytes) => (bytes, ""),
                Err(e) if e.kind() == io::ErrorKind::Unsupported => {
                    (Vec::new(), "encrypted or oversized member")
                }
                Err(e) => {
                    result.push((member, Err(e)));
                    continue;
                }
            }
        };
        result.push((member, Ok((content, status))));
    }
    if !file_match.is_ignore() {
        result.push((name.to_owned(), Ok((bytes, "archive"))));
    }
    Ok(result)
}

fn ensure_scope(
    space: Option<&str>,
    path: Option<&Path>,
) -> anyhow::Result<()> {
    ensure!(
        path.is_none() || space.is_some(),
        "a targeted refresh requires a Space name"
    );
    if let Some(path) = path {
        ensure!(
            !path.is_absolute()
                && !path.components().any(|part| matches!(
                    part,
                    Component::ParentDir
                        | Component::Prefix(_)
                        | Component::RootDir
                )),
            "refresh paths must stay relative to their Space root"
        );
    }
    Ok(())
}

fn normalize_relative(path: &Path) -> anyhow::Result<String> {
    let parts = path
        .components()
        .filter(|part| !matches!(part, Component::CurDir))
        .map(|part| {
            part.as_os_str()
                .to_str()
                .context("index paths must contain valid UTF-8")
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    Ok(parts.join("/"))
}

pub(super) fn has_hidden_component(path: &Path) -> bool {
    path.components().any(|component| {
        component
            .as_os_str()
            .to_str()
            .is_some_and(|part| part.starts_with('.'))
    })
}

fn in_scope(path: &str, scope: &str) -> bool {
    scope.is_empty()
        || path == scope
        || path
            .strip_prefix(scope)
            .is_some_and(|suffix| suffix.starts_with('/'))
}

fn record_failure(
    summary: &mut RefreshSummary,
    incomplete: bool,
    space: &Space,
    path: &Path,
    message: String,
) {
    tracing::error!(space = %space.name, path = %path.display(), error = %message, "index source refresh failed");
    summary.failures.push(RefreshFailure {
        incomplete,
        space: space.name.clone(),
        path: path.display().to_string(),
        message,
    });
}
