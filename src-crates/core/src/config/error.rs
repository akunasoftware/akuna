//! Configuration errors.

use std::io;
use std::path::PathBuf;

use thiserror::Error;

/// Errors encountered while reading or merging application configuration.
#[derive(Debug, Error)]
pub enum ConfigError {
    /// A configuration document is not a mapping.
    #[error("configuration at {path} must contain a mapping")]
    Root {
        /// Invalid configuration file.
        path: PathBuf,
    },
    /// Configuration files could not be read.
    #[error("could not read configuration at {path}: {source}")]
    Io {
        /// Path involved in the failed operation.
        path: PathBuf,
        /// Underlying filesystem error.
        #[source]
        source: io::Error,
    },
    /// A JSON configuration file is invalid.
    #[error("invalid JSON configuration at {path}: {source}")]
    Json {
        /// Invalid configuration file.
        path: PathBuf,
        /// Underlying parsing error.
        #[source]
        source: serde_json::Error,
    },
    /// A YAML configuration file is invalid.
    #[error("invalid YAML configuration at {path}: {source}")]
    Yaml {
        /// Invalid configuration file.
        path: PathBuf,
        /// Underlying parsing error.
        #[source]
        source: Box<serde_saphyr::Error>,
    },
    /// Configuration files define conflicting leaf values.
    #[error(
        "duplicate configuration at '{key}' in {path}: cannot override a leaf value"
    )]
    Duplicate {
        /// Conflicting configuration key.
        key: String,
        /// File introducing the conflict.
        path: PathBuf,
    },
    /// Merged configuration does not match the application configuration type.
    #[error("invalid merged configuration: {0}")]
    Deserialize(#[source] serde_json::Error),
    /// Configuration schema could not be serialized.
    #[error("could not serialize configuration schema: {0}")]
    Serialize(#[source] serde_json::Error),
}
