//! Akuna core knowledge tooling library.
//!
//! Enable `extraction` for structured files, `search` for live grep, and
//! `keyword` for persistent plain-text search without models, or `indexing`
//! for document extraction and model-aware indexing. Use `full` for all capabilities.
//! No features are enabled by default. Run async workflows on Tokio.
//!
//! # Example
//!
//! ```no_run
//! # #[cfg(feature = "extraction")]
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! use akuna_core::extraction::{extract_file, ExtractionConfig};
//! let options = ExtractionConfig { return_content: true, ..Default::default() };
//! let result = extract_file("path/to/file.pdf".as_ref(), &options).await?;
//! if let Some(text) = result.text {
//!     println!("{text}");
//! }
//! # Ok(())
//! # }
//! ```

/// Package name used for platform integration.
pub const PACKAGE_NAME: &str = "akuna";

/// Shared application configuration.
pub mod config;

/// Embedding checkpoint selection independent of inference features.
pub mod embedding_model;

/// Index configuration and feature-gated indexing APIs.
pub mod indexing;

/// Shared crate-local test helpers.
#[cfg(all(
    test,
    any(feature = "detection", feature = "embedding", feature = "ocr")
))]
mod testkit;

/// HEIC/HEIF byte helpers.
#[cfg(any(feature = "detection", feature = "ocr"))]
mod heif;

/// File-type detection APIs.
#[cfg(feature = "detection")]
pub mod detection;

/// Text embeddings.
#[cfg(feature = "embedding")]
pub mod embedding;

/// Text reranking APIs.
#[cfg(feature = "reranking")]
pub mod reranking;

/// Image OCR and document layout APIs.
#[cfg(feature = "ocr")]
pub mod ocr;

/// Shared ML model helpers.
#[cfg(any(
    feature = "detection",
    feature = "embedding",
    feature = "ocr",
    feature = "reranking"
))]
mod ml;

/// File extraction APIs.
#[cfg(feature = "extraction")]
pub mod extraction;

#[cfg(any(feature = "keyword", feature = "search"))]
mod traversal;

#[cfg(any(feature = "keyword", feature = "extraction"))]
mod package;

/// File-content search APIs.
#[cfg(feature = "search")]
pub mod search;
