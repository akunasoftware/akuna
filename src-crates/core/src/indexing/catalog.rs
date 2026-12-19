//! Browse retained content independently of source availability and inference.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::anyhow;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::indexing::{
    DirectoryEntry, Index, Indexer, Result, Space, invalid_request, operation,
};

/// Default number of files or chunks returned by catalog clients.
pub const DEFAULT_PAGE_SIZE: u32 = 30;
/// Maximum number of files or chunks in a catalog page.
pub const MAX_PAGE_SIZE: u32 = 100;

/// File availability in the last committed index, independent of live access.
#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default)]
pub struct SourceStatus {
    /// Files searchable by name without extracted text.
    pub skipped: usize,
    /// Safe reason counts, without paths or source metadata.
    pub skip_reasons: BTreeMap<String, usize>,
    /// Earlier content retained after a processing failure.
    pub stale: usize,
    /// Failed files with no earlier text.
    pub failed: usize,
}

impl SourceStatus {
    pub(super) fn record(&mut self, status: &str, n: usize) {
        match status {
            "" | "archive" => {}
            "stale" => self.stale += n,
            "failed" => self.failed += n,
            reason => {
                self.skipped += n;
                *self.skip_reasons.entry(reason.to_owned()).or_default() += n;
            }
        }
    }
}

/// Retained content totals across the configured Spaces.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct IndexMetrics {
    /// Configured Spaces, including empty ones.
    pub spaces: usize,
    /// Indexed files.
    pub files: i64,
    /// Searchable chunks.
    pub chunks: i64,
}

/// Retained content totals for a configured Space.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct SpaceSummary {
    /// Configured Space name.
    pub name: String,
    /// Indexed files.
    pub files: i64,
    /// Searchable chunks across those files.
    pub chunks: i64,
}

/// File identity and size without the retained content.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct FileSummary {
    /// Omitted for extracted text, otherwise archive, stale, failed or a name-only reason.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub status: String,
    /// Owning Space.
    pub space: String,
    /// Space-relative source path.
    pub path: String,
    /// Searchable chunks in this file.
    pub chunks: i64,
    /// UTF-8 byte length of the extracted text.
    pub bytes: i64,
}

/// Extracted content of an indexed file.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct FileContent {
    /// Omitted for extracted text, otherwise archive, stale, failed or a name-only reason.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub status: String,
    /// Owning Space.
    pub space: String,
    /// Space-relative source path.
    pub path: String,
    /// Full retained text from the last successful extraction.
    pub text: String,
}

/// One searchable excerpt from a retained file.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct ChunkContent {
    /// Position in the file's chunk sequence.
    pub ordinal: u32,
    /// Exact text used for this chunk.
    pub text: String,
}

impl Indexer {
    /// Committed availability counts for configured Spaces.
    pub fn source_status(&self) -> Result<BTreeMap<String, SourceStatus>> {
        let mut status = self.store.source_status().map_err(operation)?;
        status.retain(|name, _| {
            self.config.index.spaces.iter().any(|s| s.name == *name)
        });
        Ok(status)
    }

    /// Lists configured Spaces in configuration order, including empty ones.
    pub fn catalog(&self) -> Result<Vec<SpaceSummary>> {
        self.catalog_in(None)
    }

    /// Counts only the permitted Spaces, in configuration order.
    pub fn catalog_in(
        &self,
        permitted: Option<&BTreeSet<String>>,
    ) -> Result<Vec<SpaceSummary>> {
        self.config
            .index
            .spaces
            .iter()
            .filter(|space| {
                permitted.is_none_or(|allowed| allowed.contains(&space.name))
            })
            .map(|space| {
                self.store.space_summary(&space.name).map_err(operation)
            })
            .collect()
    }

    /// Summarizes indexed content without reading live sources.
    pub fn metrics(&self) -> Result<IndexMetrics> {
        self.metrics_in(None)
    }

    /// Aggregates only permitted Space counts.
    pub fn metrics_in(
        &self,
        permitted: Option<&BTreeSet<String>>,
    ) -> Result<IndexMetrics> {
        let catalog = self.catalog_in(permitted)?;
        Ok(IndexMetrics {
            spaces: catalog.len(),
            files: catalog.iter().map(|space| space.files).sum(),
            chunks: catalog.iter().map(|space| space.chunks).sum(),
        })
    }

    /// Lists up to 100 retained files in Space-relative path order.
    pub fn files(
        &self,
        space: &str,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<FileSummary>> {
        self.require_space(space)?;
        validate_limit(limit)?;
        self.store.files(space, offset, limit).map_err(operation)
    }

    /// Lists immediate children of a retained directory without opening sources.
    /// The empty path selects the root. Empty directories are not indexed.
    pub fn indexed_directory(
        &self,
        space: &str,
        path: &str,
    ) -> Result<Vec<DirectoryEntry>> {
        self.require_space(space)?;
        if !path.is_empty()
            && path.split('/').any(|part| {
                matches!(part, "" | "." | "..") || part.contains('\0')
            })
        {
            return Err(invalid_request(anyhow!(
                "expected a Space-relative directory"
            )));
        }
        self.store.indexed_directory(space, path).map_err(operation)
    }

    /// Looks up retained text by exact Space and relative path.
    pub fn file(&self, space: &str, path: &str) -> Result<Option<FileContent>> {
        self.require_space(space)?;
        self.store.file(space, path).map_err(operation)
    }

    /// Lists up to 100 retained chunks in file order.
    pub fn chunks(
        &self,
        space: &str,
        path: &str,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<ChunkContent>> {
        self.require_space(space)?;
        validate_limit(limit)?;
        self.store
            .file_chunks(space, path, offset, limit)
            .map_err(operation)
    }

    pub(super) fn require_space(&self, name: &str) -> Result<&Space> {
        self.config.index.require_space(name)
    }
}

impl Index {
    pub(super) fn require_space(&self, name: &str) -> Result<&Space> {
        self.spaces
            .iter()
            .find(|space| space.name == name)
            .ok_or_else(|| invalid_request(anyhow!("unknown Space {name:?}")))
    }
}

fn validate_limit(limit: u32) -> Result<()> {
    if !(1..=MAX_PAGE_SIZE).contains(&limit) {
        return Err(invalid_request(anyhow!(
            "page limit must be between 1 and {MAX_PAGE_SIZE}"
        )));
    }
    Ok(())
}
