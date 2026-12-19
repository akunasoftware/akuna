//! Persistent indexing configuration and embedded retrieval.
//!
//! ```
//! use akuna_core::config::AppConfig;
//! assert!(AppConfig::default().index.spaces.is_empty());
//! ```

#[cfg(feature = "keyword")]
mod archive;
#[cfg(feature = "keyword")]
mod catalog;
#[cfg(feature = "keyword")]
mod error;
#[cfg(feature = "keyword")]
mod refresh;
#[cfg(all(feature = "keyword", feature = "search"))]
pub(crate) use archive::{MAX_OUTPUT, zip_name};
#[cfg(all(feature = "keyword", feature = "search"))]
pub(crate) use refresh::{inputs, name_only};
#[cfg(all(feature = "search", feature = "keyword"))]
pub(crate) use source::open_resolved;
#[cfg(feature = "keyword")]
mod search;
#[cfg(feature = "keyword")]
mod source;
#[cfg(feature = "keyword")]
mod storage;

use std::io;
use std::path::{Component, Path, PathBuf};
#[cfg(feature = "keyword")]
use std::sync::Arc;

#[cfg(feature = "keyword")]
use anyhow::{Context, ensure};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[cfg(feature = "keyword")]
use crate::config::AppConfig;
use crate::embedding_model::EmbeddingModel;
#[cfg(all(feature = "search", feature = "keyword"))]
use crate::search::{GrepOptions, GrepSearcher, SearchError};
#[cfg(feature = "indexing")]
use crate::{
    embedding::{TextEmbedder, TextEmbedderOptions},
    reranking::TextReranker,
};

#[cfg(feature = "keyword")]
pub use catalog::{
    ChunkContent, DEFAULT_PAGE_SIZE, FileContent, FileSummary, IndexMetrics,
    MAX_PAGE_SIZE, SourceStatus, SpaceSummary,
};
#[cfg(feature = "keyword")]
pub use error::IndexingError;
#[cfg(feature = "keyword")]
pub use refresh::{
    RefreshFailure, RefreshPhase, RefreshProgress, RefreshSummary,
};
#[cfg(feature = "keyword")]
pub use search::{
    SearchHit, SearchMode, SearchOptions, SearchStage, SearchStats,
};
#[cfg(feature = "keyword")]
pub use source::{DirectoryEntry, FileMutation, Original, SourceReader};
#[cfg(feature = "keyword")]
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

/// How indexing selects an embedding checkpoint.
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
pub enum IndexEmbedding {
    /// Use the preferred locally cached checkpoint, if available.
    #[default]
    Auto,
    /// Build a keyword-only index even when models are cached.
    Disabled,
    /// Require the selected checkpoint.
    #[serde(untagged)]
    Model(EmbeddingModel),
}

impl IndexEmbedding {
    /// Resolve the checkpoint without network access or loading any weights.
    pub fn resolve(self) -> Option<EmbeddingModel> {
        match self {
            Self::Model(model) => Some(model),
            Self::Disabled => None,
            #[cfg(feature = "indexing")]
            Self::Auto => [EmbeddingModel::MiniLmL12, EmbeddingModel::MiniLmL6]
                .into_iter()
                .find(|model| crate::ml::text::model_cached(model.repo_id())),
            #[cfg(not(feature = "indexing"))]
            Self::Auto => None,
        }
    }
}

/// Configuration of one persistent collection and its source Spaces.
#[derive(Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Index {
    /// Named sources sharing this collection's storage.
    pub spaces: Vec<Space>,
    /// Defaults to automatic, offline model selection.
    pub embedding_model: IndexEmbedding,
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

/// Access to live originals, independent of retained reads and indexing.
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
pub enum SourceAccess {
    /// Only existing indexing and search workflows are enabled.
    #[default]
    Disabled,
    /// Allow directory listing and original downloads.
    ReadOnly,
    /// Also allow file creation, replacement and deletion.
    ReadWrite,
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
    /// Explicit permission for direct access to live source files.
    #[serde(default)]
    pub source_access: SourceAccess,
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
            source_access: SourceAccess::Disabled,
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
    /// A leading `~` component in trusted configuration denotes the user's home.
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
            let joined = configured_path(base, &space.path)?;
            if space.source_access != SourceAccess::Disabled
                && joined
                    .components()
                    .collect::<PathBuf>()
                    .ancestors()
                    .take_while(|part| !base.starts_with(part))
                    .any(Path::is_symlink)
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "live Space root must not be a symlink",
                ));
            }
            space.path = resolve_path(&joined, true)?;
        }
        if self
            .data_dir
            .as_ref()
            .is_some_and(|path| path.as_os_str().is_empty())
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "index data_dir must not be empty",
            ));
        }
        let data = match self.data_dir.as_deref() {
            Some(path) => configured_path(base, path)?,
            None => base.join(default_data),
        };
        self.data_dir = Some(resolve_path(&data, false)?);
        Ok(())
    }
}

// Only trusted config roots use home expansion. Requests remain Space-relative.
fn configured_path(base: &Path, path: &Path) -> io::Result<PathBuf> {
    let Ok(relative) = path.strip_prefix("~") else {
        return Ok(base.join(path));
    };
    let home = std::env::home_dir()
        .filter(|home| home.is_absolute())
        .ok_or_else(|| io::Error::other("user home directory unavailable"))?;
    Ok(home.join(relative))
}

fn resolve_path(joined: &Path, allow_unavailable: bool) -> io::Result<PathBuf> {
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
    let mut ancestor = joined;
    let mut suffix = Vec::new();
    loop {
        match std::fs::canonicalize(ancestor) {
            Ok(mut existing) => {
                for part in suffix.iter().rev() {
                    if part == ".." {
                        existing.pop();
                    } else {
                        existing.push(part);
                    }
                }
                return Ok(existing);
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                if let Some(part) = ancestor.components().next_back() {
                    suffix.push(part.as_os_str().to_os_string());
                }
                ancestor = ancestor.parent().ok_or(error)?;
            }
            Err(_) if allow_unavailable => return Ok(normalized),
            Err(error) => return Err(error),
        }
    }
}

#[cfg(feature = "keyword")]
const KEYWORD_FINGERPRINT: &str = "keyword-v1";

#[cfg(feature = "keyword")]
type Result<T> = std::result::Result<T, IndexingError>;

/// Runs an indexing workflow without fetching any missing model assets.
#[cfg(feature = "indexing")]
pub async fn cached_models_only<T>(work: impl Future<Output = T>) -> T {
    crate::ml::CACHE_ONLY.scope((), work).await
}

/// Open embedded collection shared by refresh and saved-content queries.
#[cfg(feature = "keyword")]
pub struct Indexer {
    config: Arc<AppConfig>,
    store: Store,
    model: Option<EmbeddingModel>,
    cancelled: Option<Box<dyn Fn() -> bool + Send + Sync>>,
    #[cfg(feature = "indexing")]
    embedder: Option<Arc<TextEmbedder>>,
    #[cfg(feature = "indexing")]
    reranker: Option<TextReranker>,
}

#[cfg(feature = "keyword")]
impl Indexer {
    /// Whether the configured data directory contains a canonical index.
    pub fn exists(index: &Index) -> bool {
        index.data_dir.as_deref().is_some_and(Store::exists)
    }

    /// Opens storage and repairs derived lexical data before returning.
    ///
    /// Call [`Index::resolve_paths`] before opening. Opening and repair are
    /// synchronous and can block while another owner holds the collection.
    /// Drop this indexer before reopening it, or use [`Self::try_open`].
    /// Run extraction and inference on a Tokio runtime.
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
        let directory = validate(&config.index).map_err(invalid_request)?;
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
            model: config.index.embedding_model.resolve(),
            config,
            store,
            cancelled: None,
            #[cfg(feature = "indexing")]
            embedder: None,
            #[cfg(feature = "indexing")]
            reranker: None,
        }))
    }

    /// Counts coherent publications per Space during this ownership lease.
    /// A repair advances the affected Spaces only when reads are safe again.
    pub fn publication_revisions(
        &self,
    ) -> &std::collections::BTreeMap<String, u64> {
        &self.store.published
    }

    /// Checks that retained entries were indexed under the current root,
    /// filters and single-link policy. Usable without live sources.
    pub fn verify_source_policy(&self, name: &str) -> Result<()> {
        let space = self.require_space(name)?;
        let policy = space
            .source_policy()
            .context(
                "shared source containment is unavailable on this platform",
            )
            .map_err(operation)?;
        self.store
            .verify_source_policy(name, &policy)
            .map_err(operation)
    }

    /// Installs a cooperative stop check for scans and model maintenance.
    /// Once publication begins it always finishes before returning.
    pub fn set_cancel_check(
        &mut self,
        check: impl Fn() -> bool + Send + Sync + 'static,
    ) {
        self.cancelled = Some(Box::new(check));
    }

    fn check_cancelled(&self) -> Result<()> {
        if self.cancelled.as_ref().is_some_and(|check| check()) {
            return Err(operation(
                io::Error::new(
                    io::ErrorKind::Interrupted,
                    "indexing interrupted before publication",
                )
                .into(),
            ));
        }
        Ok(())
    }

    fn selected_spaces(&self, name: Option<&str>) -> Result<&[Space]> {
        match name {
            Some(name) => self.require_space(name).map(std::slice::from_ref),
            None => Ok(&self.config.index.spaces),
        }
    }

    fn data_dir(&self) -> &Path {
        self.config
            .index
            .data_dir
            .as_deref()
            .expect("opening validates the index data directory")
    }

    /// Searches live files in one or all configured Spaces, in configuration order.
    /// Applies each Space's traversal and OCR settings and excludes index storage.
    /// Requires the `search` feature and a Tokio runtime.
    #[cfg(feature = "search")]
    pub async fn grep<W: io::Write + Send + 'static>(
        &self,
        space: Option<&str>,
        options: &GrepOptions,
        mut output: W,
    ) -> std::result::Result<W, SearchError> {
        let spaces = self.selected_spaces(space)?;
        let searcher = GrepSearcher::new(options)?;
        for source in spaces {
            output = searcher
                .search_space(source, self.data_dir(), output)
                .await?;
        }
        Ok(output)
    }

    // A lightweight refresh must never downgrade a vector collection.
    #[cfg(not(feature = "indexing"))]
    fn require_keyword_store(&self) -> Result<()> {
        if self.model.is_some()
            || self.store.has_embeddings().map_err(operation)?
        {
            return Err(invalid_request(anyhow::anyhow!(
                "refreshing or modifying a model-backed collection requires the `indexing` feature"
            )));
        }
        Ok(())
    }

    #[cfg(feature = "indexing")]
    async fn embedder(&mut self) -> Result<&Arc<TextEmbedder>> {
        if self.embedder.is_none() {
            let model = self.model
                .context("configure index.embedding_model for similarity or hybrid search")
                .map_err(invalid_request)?;
            let load = TextEmbedder::new(TextEmbedderOptions {
                model,
                ..Default::default()
            });
            let loaded =
                if self.config.index.embedding_model == IndexEmbedding::Auto {
                    cached_models_only(load).await
                } else {
                    load.await
                };
            self.embedder = Some(Arc::new(
                loaded.map_err(|error| operation(error.into()))?,
            ));
        }
        self.embedder
            .as_ref()
            .context("embedding model was not initialized")
            .map_err(operation)
    }

    #[cfg(feature = "indexing")]
    async fn configured_embedder(
        &mut self,
    ) -> Result<Option<&Arc<TextEmbedder>>> {
        if self.model.is_none() {
            return Ok(None);
        }
        self.embedder().await.map(Some)
    }

    async fn embedding_fingerprint(&mut self) -> Result<String> {
        #[cfg(feature = "indexing")]
        if let Some(embedder) = self.configured_embedder().await? {
            let model = embedder
                .fingerprint()
                .map_err(|error| operation(error.into()))?;
            let policy = crate::ml::chunking::policy_fingerprint();
            return Ok(blake3::hash(
                format!("{}:{policy}:{model}", env!("CARGO_PKG_VERSION"))
                    .as_bytes(),
            )
            .to_hex()
            .to_string());
        }
        Ok(KEYWORD_FINGERPRINT.to_owned())
    }
}

#[cfg(feature = "keyword")]
fn validate(index: &Index) -> anyhow::Result<&Path> {
    ensure!(
        !index.spaces.is_empty(),
        "configure at least one Space before indexing or searching"
    );
    let directory = index
        .data_dir
        .as_deref()
        .context("index data_dir is unresolved")?;
    // Independent callers can construct Index directly. A storage alias
    // would defeat lexical exclusions in traversal and live file access.
    ensure!(
        directory.is_absolute() && resolve_path(directory, false)? == directory,
        "index data_dir is not resolved, call Index::resolve_paths before opening"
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
            !space.path.starts_with(directory),
            "Space {} must be outside the index data directory",
            space.name
        );
        ensure!(
            space.path.is_absolute()
                && resolve_path(&space.path, true)? == space.path,
            "Space {} path is not resolved, call Index::resolve_paths before opening",
            space.name
        );
    }
    Ok(directory)
}

#[cfg(feature = "keyword")]
pub(super) fn operation(error: anyhow::Error) -> IndexingError {
    IndexingError::Operation {
        source: error.into_boxed_dyn_error(),
    }
}

#[cfg(feature = "keyword")]
pub(super) fn invalid_request(error: anyhow::Error) -> IndexingError {
    IndexingError::InvalidRequest {
        source: error.into_boxed_dyn_error(),
    }
}

#[cfg(all(feature = "keyword", test))]
mod tests;
