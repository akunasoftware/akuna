//! Scoped incremental refresh preserving entries when sources cannot be read.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Component, Path};

use anyhow::{Context, ensure};
use ignore::{Walk, WalkBuilder, overrides::OverrideBuilder};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::extraction::{ExtractionConfig, extract_file};
use crate::indexing::search::embed_chunks;
use crate::indexing::storage::StoredEntry;
use crate::indexing::{Indexer, Result, Space, invalid_request, operation};

/// A source operation that failed without discarding its retained content.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct RefreshFailure {
    /// Source Space.
    pub space: String,
    /// Source path or refresh scope.
    pub path: String,
    /// Human-readable error chain.
    pub message: String,
}

/// Completed refresh counts, including recoverable per-source failures.
#[derive(Debug, Default, Deserialize, Serialize, JsonSchema)]
pub struct RefreshSummary {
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
    // Always walk from the root so targeted operations obey ancestor rules.
    pub(crate) fn walker(
        &self,
        target: &Path,
        data_dir: &Path,
    ) -> std::result::Result<Walk, ignore::Error> {
        let mut builder = WalkBuilder::new(&self.path);
        builder
            .hidden(!self.hidden)
            .follow_links(self.follow)
            .require_git(false);
        if self.no_ignore {
            builder.standard_filters(false);
        }
        let mut overrides = OverrideBuilder::new(&self.path);
        for glob in &self.globs {
            overrides.add(glob)?;
        }
        builder.overrides(overrides.build()?);
        let excluded = data_dir.to_owned();
        let include_hidden = self.hidden;
        let follow = self.follow;
        let space_root = self.path.clone();
        let selected = target.to_owned();
        builder.filter_entry(move |entry| {
            if entry.path().starts_with(&excluded) {
                return false;
            }
            if follow
                && fs::canonicalize(entry.path())
                    .is_ok_and(|path| path.starts_with(&excluded))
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

impl Indexer {
    /// Refreshes all Spaces, one Space, or one relative file/directory within a Space.
    /// Source failures preserve previous entries and are returned in the summary.
    pub async fn refresh(
        &mut self,
        space: Option<&str>,
        path: Option<&Path>,
    ) -> Result<RefreshSummary> {
        ensure_scope(space, path).map_err(invalid_request)?;
        let spaces = self
            .config
            .index
            .spaces
            .iter()
            .filter(|item| space.is_none_or(|name| item.name == name))
            .cloned()
            .collect::<Vec<_>>();
        if let Some(name) = space
            && spaces.is_empty()
        {
            return Err(invalid_request(anyhow::anyhow!(
                "unknown Space: {name}"
            )));
        }
        self.store.repair_if_needed().map_err(operation)?;
        self.ensure_embeddings_current().await?;
        let retained = self.store.entries().map_err(operation)?;
        let data_dir = self
            .config
            .index
            .data_dir
            .as_ref()
            .context("index storage directory is unresolved")
            .map_err(operation)?
            .clone();
        let mut embedding = None;
        let mut upserts = Vec::new();
        let mut deletions = Vec::new();
        let mut summary = RefreshSummary::default();

        for source in spaces {
            let scope = path.unwrap_or_else(|| Path::new(""));
            let target = source.path.join(scope);
            // Even a confirmed missing target cannot imply deletion if its Space root is unavailable.
            let root = fs::metadata(&source.path);
            match root {
                Ok(metadata) if metadata.is_dir() => {}
                Ok(_) => {
                    record_failure(
                        &mut summary,
                        &source,
                        &source.path,
                        "Space root is not a directory".into(),
                    );
                    continue;
                }
                Err(error) => {
                    record_failure(
                        &mut summary,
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
                    let entry = match entry {
                        Ok(entry) => entry,
                        Err(error) => {
                            complete = false;
                            record_failure(
                                &mut summary,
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
                            &source,
                            entry.path(),
                            error.to_string(),
                        );
                    }
                    if !entry.file_type().is_some_and(|kind| kind.is_file()) {
                        continue;
                    }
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
                                &source,
                                entry.path(),
                                error.to_string(),
                            );
                            continue;
                        }
                    };
                    seen.insert(relative.clone());
                    let prior = retained.iter().find(|item| {
                        item.space == source.name && item.path == relative
                    });
                    if embedding.is_none() {
                        embedding = Some(self.embedding_fingerprint().await?);
                    }
                    let fingerprint = embedding
                        .as_deref()
                        .context("embedding fingerprint was not initialized")
                        .map_err(operation)?;
                    match self
                        .refresh_file(
                            &source,
                            entry.path(),
                            &relative,
                            prior,
                            fingerprint,
                        )
                        .await
                    {
                        Ok(Some(updated)) => {
                            summary.updated += 1;
                            upserts.push(updated);
                        }
                        Ok(None) => summary.unchanged += 1,
                        Err(error) => record_failure(
                            &mut summary,
                            &source,
                            entry.path(),
                            format!("{error:#}"),
                        ),
                    }
                }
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
        deletions.sort();
        deletions.dedup();
        summary.removed = deletions.len();
        self.store.commit(&upserts, &deletions).map_err(operation)?;
        Ok(summary)
    }

    async fn refresh_file(
        &mut self,
        space: &Space,
        path: &Path,
        relative: &str,
        prior: Option<&StoredEntry>,
        embedding: &str,
    ) -> anyhow::Result<Option<StoredEntry>> {
        let bytes = fs::read(path)
            .with_context(|| format!("could not read {}", path.display()))?;
        let source_hash = blake3::hash(&bytes).to_hex().to_string();
        const EXTRACTION_POLICY_VERSION: &str = "retained-extraction-v1";
        let extraction_fingerprint = format!(
            "{}:{EXTRACTION_POLICY_VERSION}:ocr={}",
            env!("CARGO_PKG_VERSION"),
            space.ocr
        );
        if prior.is_some_and(|entry| {
            entry.source_hash == source_hash
                && entry.extraction_fingerprint == extraction_fingerprint
                && entry.embedding_fingerprint == embedding
        }) {
            return Ok(None);
        }

        let options = ExtractionConfig {
            return_metadata: true,
            return_content: true,
            return_parts: true,
            ocr: space.ocr.then(Default::default),
        };
        let extracted = extract_file(path, &options)
            .await
            .with_context(|| format!("could not extract {}", path.display()))?;
        let source_hash = extracted
            .metadata
            .as_ref()
            .map_or(source_hash, |metadata| metadata.hash.clone());
        let text = extracted.text.clone().unwrap_or_default();
        let extraction_json = serde_json::to_string(&extracted)?;
        let embedder = self.embedder().await?;
        let chunks = embed_chunks(embedder, &text, relative)?;
        Ok(Some(StoredEntry {
            space: space.name.clone(),
            path: relative.to_owned(),
            source_hash,
            extraction_fingerprint,
            embedding_fingerprint: embedding.to_owned(),
            text,
            extraction_json,
            chunks,
        }))
    }
}

fn ensure_scope(
    space: Option<&str>,
    path: Option<&Path>,
) -> anyhow::Result<()> {
    ensure!(
        path.is_none() || space.is_some(),
        "a targeted refresh requires --space NAME"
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

fn has_hidden_component(path: &Path) -> bool {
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
    space: &Space,
    path: &Path,
    message: String,
) {
    tracing::error!(space = %space.name, path = %path.display(), error = %message, "index source refresh failed");
    summary.failures.push(RefreshFailure {
        space: space.name.clone(),
        path: path.display().to_string(),
        message,
    });
}
