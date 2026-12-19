//! Indexing and retained-search errors.

/// A persistent indexing or search operation failed.
#[derive(Debug, thiserror::Error)]
pub enum IndexingError {
    /// Request options or index configuration cannot be used.
    #[error("invalid index request: {source}")]
    InvalidRequest {
        /// Validation error retaining its operation context.
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    /// A live source operation failed before the requested change was applied.
    #[error("source file operation failed: {0}")]
    Source(#[from] std::io::Error),
    /// Configuration, model processing, traversal or storage failed.
    #[error("index operation failed: {source}")]
    Operation {
        /// Underlying error with its operation context.
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
}
