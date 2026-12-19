//! Search errors.

use crate::detection::DetectionError;
use crate::extraction::FileExtractionError;

/// Errors raised while searching file contents.
#[derive(Debug, thiserror::Error)]
pub enum SearchError {
    /// The search pattern is invalid.
    #[error("invalid pattern: {0}")]
    InvalidPattern(#[from] grep_regex::Error),
    /// The configured search scope is invalid.
    #[cfg(feature = "keyword")]
    #[error(transparent)]
    Index(#[from] crate::indexing::IndexingError),
    /// A traversal rule or filesystem walk failed.
    #[error("traversal failed: {0}")]
    Walk(#[from] ignore::Error),
    /// File-type detection failed to initialize or run.
    #[error("detection failed: {0}")]
    Detection(#[from] DetectionError),
    /// Extraction failed on the searched input.
    #[error("extraction failed: {0}")]
    Extraction(#[from] FileExtractionError),
    /// Reading or writing failed.
    #[error("io failed: {0}")]
    Io(#[from] std::io::Error),
    /// A search worker failed.
    #[error("worker failed: {0}")]
    Worker(#[from] tokio::task::JoinError),
    /// The searched input yielded no searchable text.
    #[error("no searchable text in input")]
    NoText,
}
