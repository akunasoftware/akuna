//! Browse retained content independently of source availability and inference.

use anyhow::anyhow;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::indexing::{Indexer, Result, invalid_request, operation};

// Keep a single browse request from returning an entire large collection.
const MAX_PAGE_SIZE: u32 = 100;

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
    /// Lists configured Spaces in configuration order, including empty ones.
    pub fn catalog(&self) -> Result<Vec<SpaceSummary>> {
        self.config
            .index
            .spaces
            .iter()
            .map(|space| {
                self.store.space_summary(&space.name).map_err(operation)
            })
            .collect()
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

    fn require_space(&self, name: &str) -> Result<()> {
        if !self
            .config
            .index
            .spaces
            .iter()
            .any(|space| space.name == name)
        {
            return Err(invalid_request(anyhow!("unknown Space {name:?}")));
        }
        Ok(())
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
