//! Persistent indexing configuration and embedded retrieval.
//!
//! ```
//! use akuna_core::config::AppConfig;
//! assert!(AppConfig::default().index.spaces.is_empty());
//! ```

#[cfg(feature = "indexing")]
mod catalog;
#[cfg(feature = "indexing")]
mod error;
#[cfg(feature = "indexing")]
mod refresh;
#[cfg(feature = "indexing")]
mod search;
#[cfg(feature = "indexing")]
mod storage;

use std::io;
use std::path::{Component, Path, PathBuf};
#[cfg(feature = "indexing")]
use std::sync::Arc;

#[cfg(feature = "indexing")]
use anyhow::{Context, ensure};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::embedding_model::EmbeddingModel;
#[cfg(feature = "indexing")]
use crate::{
    config::AppConfig,
    embedding::{TextEmbedder, TextEmbedderOptions},
    reranking::TextReranker,
};

#[cfg(feature = "indexing")]
pub use catalog::{ChunkContent, FileContent, FileSummary, SpaceSummary};
#[cfg(feature = "indexing")]
pub use error::IndexingError;
#[cfg(feature = "indexing")]
pub use refresh::{RefreshFailure, RefreshSummary};
#[cfg(feature = "indexing")]
pub use search::{SearchHit, SearchMode, SearchOptions};
#[cfg(feature = "indexing")]
use storage::Store;

/// Language analysis used consistently for indexed text and query terms.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    Deserialize,
    Serialize,
    JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum TextAnalysis {
    /// Unicode tokenization and lowercasing without language-specific stemming.
    #[default]
    Unicode,
    /// Unicode tokenization, lowercasing and English stemming.
    English,
}

/// Configuration of one persistent collection and its source Spaces.
#[derive(Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Index {
    /// Named sources sharing this collection's storage.
    pub spaces: Vec<Space>,
    /// Embedding checkpoint used for both stored chunks and vector queries.
    pub embedding_model: EmbeddingModel,
    /// Language analysis used for keyword retrieval.
    pub analysis: TextAnalysis,
    /// Storage directory; defaults to the configuration's application data location.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_dir: Option<PathBuf>,
}

/// Supported source kinds.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SpaceKind {
    /// A local filesystem directory.
    /// Remote S3 and Git sources are deliberately not implemented.
    #[default]
    Local,
}

/// Configuration of a named filesystem-backed source.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Space {
    /// Unique identity within the Index, independent of the source root.
    pub name: String,
    /// Source kind; currently only local directories are supported.
    #[serde(default, rename = "type")]
    pub kind: SpaceKind,
    /// Directory linked to this Space.
    pub path: PathBuf,
    /// Include hidden files and directories.
    #[serde(default)]
    pub hidden: bool,
    /// Ignore ignore-file rules when traversing this Space.
    #[serde(default)]
    pub no_ignore: bool,
    /// Follow symbolic links during traversal.
    #[serde(default)]
    pub follow: bool,
    /// Recognize text in supported images.
    #[serde(default = "enabled")]
    pub ocr: bool,
    /// Traversal overrides; positive globs include and `!` excludes.
    #[serde(default)]
    pub globs: Vec<String>,
}

fn enabled() -> bool {
    true
}

impl Default for Space {
    fn default() -> Self {
        Self {
            name: String::new(),
            kind: SpaceKind::Local,
            path: PathBuf::new(),
            hidden: false,
            no_ignore: false,
            follow: false,
            ocr: true,
            globs: Vec::new(),
        }
    }
}

impl Index {
    /// Anchors configured source paths and storage independently of the process directory.
    /// Missing source directories remain representable so saved content stays searchable.
    pub fn resolve_paths(
        &mut self,
        base: &Path,
        default_data: &Path,
    ) -> io::Result<()> {
        if !base.is_absolute() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "index path base must be absolute",
            ));
        }
        for space in &mut self.spaces {
            if space.path.as_os_str().is_empty() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "Space path must not be empty",
                ));
            }
            space.path = resolve_path(base, &space.path, true)?;
        }
        self.data_dir = Some(match &self.data_dir {
            Some(path) => resolve_path(base, path, false)?,
            None => resolve_path(base, default_data, false)?,
        });
        Ok(())
    }
}

fn resolve_path(
    base: &Path,
    path: &Path,
    allow_unavailable: bool,
) -> io::Result<PathBuf> {
    let joined = if path.is_absolute() {
        path.to_path_buf()
    } else {
        base.join(path)
    };
    let normalized =
        joined
            .components()
            .fold(PathBuf::new(), |mut result, component| {
                match component {
                    Component::CurDir => {}
                    Component::ParentDir => {
                        result.pop();
                    }
                    component => result.push(component.as_os_str()),
                }
                result
            });
    let mut ancestor = joined.as_path();
    let mut suffix = Vec::new();
    loop {
        match std::fs::canonicalize(ancestor) {
            Ok(mut existing) => {
                for part in suffix.iter().rev() {
                    existing.push(part);
                }
                return Ok(existing);
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                if let Some(name) = ancestor.file_name() {
                    suffix.push(name.to_os_string());
                }
                ancestor = ancestor.parent().ok_or(error)?;
            }
            Err(_) if allow_unavailable => return Ok(normalized),
            Err(error) => return Err(error),
        }
    }
}

#[cfg(feature = "indexing")]
type Result<T> = std::result::Result<T, IndexingError>;

/// Open embedded collection shared by refresh and saved-content queries.
#[cfg(feature = "indexing")]
pub struct Indexer {
    config: Arc<AppConfig>,
    store: Store,
    embedder: Option<TextEmbedder>,
    reranker: Option<TextReranker>,
}

#[cfg(feature = "indexing")]
impl Indexer {
    /// Whether the configured data directory contains a canonical index.
    pub fn exists(index: &Index) -> bool {
        index
            .data_dir
            .as_deref()
            .is_some_and(|dir| dir.join(storage::DATABASE_FILE).is_file())
    }

    /// Opens storage and repairs derived lexical data before returning.
    pub async fn open(config: Arc<AppConfig>) -> Result<Self> {
        Self::open_with_lease(config, true)?
            .context("index publication lease was not acquired")
            .map_err(operation)
    }

    /// Opens storage without waiting for another process's publication lease.
    /// Returns `None` when another Indexer already owns the collection.
    pub async fn try_open(config: Arc<AppConfig>) -> Result<Option<Self>> {
        Self::open_with_lease(config, false)
    }

    fn open_with_lease(
        config: Arc<AppConfig>,
        wait: bool,
    ) -> Result<Option<Self>> {
        validate(&config.index).map_err(invalid_request)?;
        let directory = config
            .index
            .data_dir
            .as_deref()
            .context("index storage directory is not resolved")
            .map_err(operation)?;
        let store = if wait {
            Some(
                Store::open(directory, config.index.analysis)
                    .map_err(operation)?,
            )
        } else {
            Store::try_open(directory, config.index.analysis)
                .map_err(operation)?
        };
        Ok(store.map(|store| Self {
            config,
            store,
            embedder: None,
            reranker: None,
        }))
    }

    pub(super) async fn embedder(&mut self) -> Result<&TextEmbedder> {
        if self.embedder.is_none() {
            self.embedder = Some(
                TextEmbedder::new(TextEmbedderOptions {
                    model: self.config.index.embedding_model,
                    ..Default::default()
                })
                .await
                .map_err(|error| operation(error.into()))?,
            );
        }
        self.embedder
            .as_ref()
            .context("embedding model was not initialized")
            .map_err(operation)
    }

    pub(super) async fn embedding_fingerprint(&mut self) -> Result<String> {
        let model = self
            .embedder()
            .await?
            .fingerprint()
            .map_err(|error| operation(error.into()))?;
        let policy = crate::ml::chunking::policy_fingerprint();
        Ok(blake3::hash(
            format!("{}:{policy}:{model}", env!("CARGO_PKG_VERSION"))
                .as_bytes(),
        )
        .to_hex()
        .to_string())
    }
}

#[cfg(feature = "indexing")]
fn validate(index: &Index) -> anyhow::Result<()> {
    ensure!(
        !index.spaces.is_empty(),
        "configure at least one Space before indexing or searching"
    );
    let mut names = std::collections::BTreeSet::new();
    for space in &index.spaces {
        ensure!(
            !space.name.trim().is_empty(),
            "Space names must not be empty"
        );
        ensure!(
            names.insert(&space.name),
            "duplicate Space name: {}",
            space.name
        );
        ensure!(
            space.path.is_absolute(),
            "Space {} path is not resolved",
            space.name
        );
    }
    ensure!(
        index
            .data_dir
            .as_ref()
            .is_some_and(|path| path.is_absolute()),
        "index data_dir must be resolved to an absolute path"
    );
    Ok(())
}

#[cfg(feature = "indexing")]
pub(super) fn operation(error: anyhow::Error) -> IndexingError {
    IndexingError::Operation {
        source: error.into_boxed_dyn_error(),
    }
}

#[cfg(feature = "indexing")]
pub(super) fn invalid_request(error: anyhow::Error) -> IndexingError {
    IndexingError::InvalidRequest {
        source: error.into_boxed_dyn_error(),
    }
}
