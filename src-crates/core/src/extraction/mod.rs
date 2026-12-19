//! File content and metadata extraction with structured parts.
//!
//! # Example
//!
//! ```rust,no_run
//! use akuna_core::extraction::{extract_file, ExtractionConfig};
//!
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! let result = extract_file("path/to/file.pdf".as_ref(), &ExtractionConfig::default()).await?;
//! # Ok(())
//! # }
//! ```

mod document;
mod errors;
mod extractors;
mod metadata;
mod pipeline;
mod provenance;
mod types;

#[cfg(test)]
mod tests;

pub use crate::detection::DetectionOrigin;
#[cfg(feature = "indexing")]
pub(crate) use document::ExtractionCache;
#[cfg(any(
    feature = "indexing",
    all(feature = "search", feature = "keyword")
))]
pub(crate) use document::from_bytes_with_source_path;
pub use document::{extract_bytes, extract_file};
pub use errors::FileExtractionError;
#[cfg(feature = "keyword")]
pub(crate) use extractors::office::validate_package;
pub(in crate::extraction) use types::DocumentContent;
pub use types::{
    ExtractionBbox, ExtractionConfig, ExtractionMetadata, ExtractionPart,
    ExtractionPipelineStep, ExtractionPipelineStepKind, ExtractionProvenance,
    ExtractionResult, PartKind,
};
