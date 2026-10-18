//! Indexing capability.
//!
//! ```
//! use akuna_core::config::AppConfig;
//!
//! let config = AppConfig::default();
//! assert!(config.index.spaces.is_empty());
//! ```

use std::path::PathBuf;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Configuration of the spaces belonging to an index.
#[derive(Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Index {
    /// Spaces included in the index.
    pub spaces: Vec<Space>,
}

/// Configuration of a filesystem-backed space.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Space {
    /// Filesystem path linked to this space.
    pub path: PathBuf,
}

/// Indexing job entry point; currently performs no indexing.
#[cfg(feature = "indexing")]
pub fn run(_index: &Index) {
    // TODO: Index the configured spaces once indexing behavior is defined.
}
