//! Shared retained-index operations for live transports and source watching.

use std::io::{Cursor, ErrorKind};
use std::path::PathBuf;
use std::sync::Arc;
use std::thread::JoinHandle;

use akuna_core::config::AppConfig;
use akuna_core::indexing::{
    Indexer, IndexingError, RefreshSummary, SearchHit, SearchOptions,
};
use akuna_core::search::{GrepOptions, GrepSearcher, SearchError};
use anyhow::{Context, Result};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use tokio::sync::{mpsc, oneshot, watch};

use crate::serve::watcher::{ChangeBatch, SourceWatcher};

// Bound admission while synchronous model work occupies the retained owner.
const OPERATION_QUEUE_CAPACITY: usize = 32;
// Cap the combined output across Spaces, including one very large match.
const MAX_GREP_BYTES: usize = 1024 * 1024;
const MAX_CONTEXT_LINES: usize = 1000;
// Match the existing ML test/FFI stack budget for model loading and inference.
// This is one retained owner, rather than a large-stack thread per request.
const INDEX_OWNER_STACK_BYTES: usize = 128 * 1024 * 1024;

/// Human-readable saved-content search and shared retrieval options.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct SearchRequest {
    pub(crate) query: String,
    #[serde(default)]
    pub(crate) options: SearchOptions,
}

/// Live grep restricted to the host's configured Spaces.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct GrepRequest {
    pub(crate) options: GrepOptions,
    #[serde(default)]
    pub(crate) space: Option<String>,
}

/// Full, named-Space, or Space-relative incremental refresh.
#[derive(Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct IndexRequest {
    pub(crate) space: Option<String>,
    pub(crate) path: Option<PathBuf>,
}

/// Plain text produced by the shared grep implementation.
#[derive(Debug, Serialize, JsonSchema)]
pub(crate) struct GrepOutput {
    pub(crate) output: String,
}

/// Readiness independent of potentially long-running model operations.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub(crate) struct RuntimeHealth {
    pub(crate) ready: bool,
    pub(crate) degraded: bool,
    pub(crate) last_error: Option<String>,
}

/// Admission, validation, or shared engine operation failure.
#[derive(Debug, thiserror::Error)]
pub(crate) enum OperationError {
    #[error("indexed file not found")]
    NotFound,
    #[error("the retained index is still initializing")]
    NotReady,
    #[error("the operation queue is full; retry after current work completes")]
    Busy,
    #[error("the retained index is unavailable or shutting down")]
    Unavailable,
    #[error("{message}")]
    InvalidRequest { message: String },
    #[error("{source:#}")]
    Failed {
        #[source]
        source: anyhow::Error,
    },
}

type OperationResult<T> = std::result::Result<T, OperationError>;

enum Command {
    Read(Box<dyn FnOnce(&Indexer) + Send>),
    Search(
        SearchRequest,
        oneshot::Sender<OperationResult<Vec<SearchHit>>>,
    ),
    Grep(GrepRequest, oneshot::Sender<OperationResult<GrepOutput>>),
    Index(
        IndexRequest,
        oneshot::Sender<OperationResult<RefreshSummary>>,
    ),
}

/// Cloneable interface shared by HTTP, MCP and forwarded CLI requests.
#[derive(Clone)]
pub(crate) struct IndexClient {
    pub(super) snapshot: bool,
    requests: mpsc::Sender<Command>,
    health: watch::Receiver<RuntimeHealth>,
    stopping: watch::Receiver<bool>,
}

impl IndexClient {
    pub(super) async fn read<T: Send + 'static>(
        &self,
        read: impl FnOnce(&Indexer) -> Result<T, IndexingError> + Send + 'static,
    ) -> OperationResult<T> {
        let (response, reply) = oneshot::channel();
        self.admit(Command::Read(Box::new(move |indexer| {
            if !response.is_closed() {
                let _ = response.send(read(indexer).map_err(index_error));
            }
        })))?;
        reply.await.map_err(|_| OperationError::Unavailable)?
    }

    pub(crate) fn health(&self) -> RuntimeHealth {
        let mut health = self.health.borrow().clone();
        if *self.stopping.borrow() || self.requests.is_closed() {
            health.ready = false;
        }
        health
    }

    pub(crate) async fn closed(&self) {
        self.requests.closed().await;
    }

    pub(crate) async fn search(
        &self,
        request: SearchRequest,
    ) -> OperationResult<Vec<SearchHit>> {
        let (response, reply) = oneshot::channel();
        self.admit(Command::Search(request, response))?;
        reply.await.map_err(|_| OperationError::Unavailable)?
    }

    pub(crate) async fn grep(
        &self,
        request: GrepRequest,
    ) -> OperationResult<GrepOutput> {
        let options = &request.options;
        if options
            .context
            .max(options.before_context)
            .max(options.after_context)
            > MAX_CONTEXT_LINES
        {
            return Err(OperationError::InvalidRequest {
                message: format!(
                    "grep context cannot exceed {MAX_CONTEXT_LINES} lines"
                ),
            });
        }
        let (response, reply) = oneshot::channel();
        self.admit(Command::Grep(request, response))?;
        reply.await.map_err(|_| OperationError::Unavailable)?
    }

    pub(crate) async fn index(
        &self,
        request: IndexRequest,
    ) -> OperationResult<RefreshSummary> {
        let (response, reply) = oneshot::channel();
        self.admit(Command::Index(request, response))?;
        reply.await.map_err(|_| OperationError::Unavailable)?
    }

    fn admit(&self, command: Command) -> OperationResult<()> {
        if self.snapshot
            && matches!(command, Command::Index(..) | Command::Grep(..))
        {
            return Err(OperationError::InvalidRequest {
                message: "snapshot hosting has no live sources".into(),
            });
        }
        if *self.stopping.borrow() || self.requests.is_closed() {
            return Err(OperationError::Unavailable);
        }
        if !self.health.borrow().ready {
            return Err(OperationError::NotReady);
        }
        self.requests
            .try_send(command)
            .map_err(|error| match error {
                mpsc::error::TrySendError::Full(_) => OperationError::Busy,
                mpsc::error::TrySendError::Closed(_) => {
                    OperationError::Unavailable
                }
            })
    }
}

/// Owns one model-retaining worker and its native source watcher.
pub(crate) struct IndexRuntime {
    client: IndexClient,
    stopping: watch::Sender<bool>,
    worker: Option<JoinHandle<Result<()>>>,
}

impl IndexRuntime {
    /// Returns after storage and watches open, while initial reconciliation continues.
    pub(crate) async fn start(
        config: Arc<AppConfig>,
        snapshot: bool,
    ) -> Result<Self> {
        anyhow::ensure!(
            !snapshot || Indexer::exists(&config.index),
            "snapshot hosting requires an existing index"
        );
        let (requests, receiver) = mpsc::channel(OPERATION_QUEUE_CAPACITY);
        let (health, status) = watch::channel(RuntimeHealth {
            ready: false,
            degraded: false,
            last_error: None,
        });
        let (stopping, stop) = watch::channel(false);
        let (started, ready) = oneshot::channel();
        let worker_stop = stop.clone();
        let worker = std::thread::Builder::new()
            .name(format!("{}-index", crate::APP_NAME))
            .stack_size(INDEX_OWNER_STACK_BYTES)
            .spawn(move || {
                let runtime =
                    match tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                    {
                        Ok(runtime) => runtime,
                        Err(error) => {
                            let _ = started.send(Err(anyhow::anyhow!(
                            "could not create retained index executor: {error}"
                        )));
                            return Err(error.into());
                        }
                    };
                runtime.block_on(run(
                    config,
                    snapshot,
                    receiver,
                    health,
                    worker_stop,
                    started,
                ))
            })
            .context("could not start retained index owner")?;
        let instance = Self {
            client: IndexClient {
                snapshot,
                requests,
                health: status,
                stopping: stop,
            },
            stopping,
            worker: Some(worker),
        };
        match ready.await {
            Ok(Ok(())) => Ok(instance),
            Ok(Err(error)) => {
                let _ = instance.shutdown().await;
                Err(error)
            }
            Err(_) => {
                instance.shutdown().await?;
                anyhow::bail!(
                    "retained index owner stopped during initialization"
                )
            }
        }
    }

    pub(crate) fn client(&self) -> IndexClient {
        self.client.clone()
    }

    /// Finishes active work, rejects pending work, then releases the index lease.
    pub(crate) async fn shutdown(mut self) -> Result<()> {
        let _ = self.stopping.send(true);
        let Some(worker) = self.worker.take() else {
            return Ok(());
        };
        tokio::task::spawn_blocking(move || worker.join())
            .await
            .context("could not join retained index owner")?
            .map_err(|_| anyhow::anyhow!("retained index owner panicked"))?
    }
}

impl Drop for IndexRuntime {
    fn drop(&mut self) {
        let _ = self.stopping.send(true);
    }
}

async fn run(
    config: Arc<AppConfig>,
    snapshot: bool,
    mut requests: mpsc::Receiver<Command>,
    health: watch::Sender<RuntimeHealth>,
    mut stopping: watch::Receiver<bool>,
    started: oneshot::Sender<Result<()>>,
) -> Result<()> {
    let initialized = initialize(Arc::clone(&config), snapshot).await;
    let (mut indexer, mut watcher) = match initialized {
        Ok(opened) => opened,
        Err(error) => {
            let _ = started.send(Err(anyhow::anyhow!("{error:#}")));
            return Err(error);
        }
    };
    let pending = watcher.as_ref().map(SourceWatcher::pending);
    if started.send(Ok(())).is_err() {
        return Ok(());
    }
    if let Some(watcher) = &watcher {
        match indexer.refresh(None, None).await {
            Ok(summary) => set_health(
                &health,
                refresh_error(&summary).or_else(|| watcher.last_error()),
            ),
            Err(error) => {
                let source = anyhow::Error::new(error);
                health.send_replace(RuntimeHealth {
                    ready: false,
                    degraded: true,
                    last_error: Some(format!("{source:#}")),
                });
                return Err(source);
            }
        }
    } else {
        set_health(&health, None);
    }
    loop {
        if *stopping.borrow() {
            break;
        }
        tokio::select! {
            changed = stopping.changed() => {
                if changed.is_err() || *stopping.borrow() { break; }
            }
            command = requests.recv() => {
                let Some(command) = command else { break; };
                execute(command, &mut indexer, &config, &health, watcher.as_ref().and_then(SourceWatcher::last_error)).await;
            }
            Some(changes) = async {
                let pending = pending.as_ref()?;
                pending.notified().await;
                Some(pending.take())
            } => {
                let Some(watcher) = &mut watcher else { continue };
                let watch_error = watcher.reconcile_changes(&changes).err().map(|error| format!("{error:#}"));
                refresh_changes(changes, watch_error, &mut indexer, &health, &stopping).await;
            }
        }
    }
    health.send_replace(RuntimeHealth {
        ready: false,
        degraded: false,
        last_error: None,
    });
    requests.close();
    drop(watcher);
    // Dropping queued replies wakes callers with Unavailable without running work.
    while requests.try_recv().is_ok() {}
    Ok(())
}

async fn initialize(
    config: Arc<AppConfig>,
    snapshot: bool,
) -> Result<(Indexer, Option<SourceWatcher>)> {
    let indexer = Indexer::try_open(Arc::clone(&config)).await?.context(
        "index already has an owner; connect to its running service",
    )?;
    let watcher = (!snapshot)
        .then(|| SourceWatcher::start(&config))
        .transpose()?;
    Ok((indexer, watcher))
}

async fn execute(
    command: Command,
    indexer: &mut Indexer,
    config: &AppConfig,
    health: &watch::Sender<RuntimeHealth>,
    watch_error: Option<String>,
) {
    match command {
        Command::Read(read) => read(indexer),
        Command::Search(request, reply) => {
            if reply.is_closed() {
                return;
            }
            let result = indexer
                .search(&request.query, &request.options)
                .await
                .map_err(index_error);
            if let Err(OperationError::Failed { source }) = &result {
                set_health(health, Some(format!("{source:#}")));
            }
            let _ = reply.send(result);
        }
        Command::Grep(request, reply) => {
            if reply.is_closed() {
                return;
            }
            let result = grep(request, config).await;
            let _ = reply.send(result);
        }
        Command::Index(request, reply) => {
            if reply.is_closed() {
                return;
            }
            let result = indexer
                .refresh(request.space.as_deref(), request.path.as_deref())
                .await
                .map_err(index_error);
            match &result {
                Ok(summary) => {
                    set_health(health, refresh_error(summary).or(watch_error))
                }
                Err(OperationError::InvalidRequest { .. }) => {}
                Err(error) => set_health(health, Some(error.to_string())),
            }
            let _ = reply.send(result);
        }
    }
}

async fn grep(
    request: GrepRequest,
    config: &AppConfig,
) -> OperationResult<GrepOutput> {
    let data_dir = config
        .index
        .data_dir
        .as_deref()
        .ok_or(OperationError::Unavailable)?;
    let spaces = &config.index.spaces;
    let selected = match request.space {
        Some(name) => std::slice::from_ref(
            spaces.iter().find(|space| space.name == name).ok_or_else(
                || OperationError::InvalidRequest {
                    message: format!("unknown Space {name:?}"),
                },
            )?,
        ),
        None => spaces.as_slice(),
    };
    let searcher = GrepSearcher::new(&request.options).map_err(grep_error)?;
    let mut output = Cursor::new(vec![0_u8; MAX_GREP_BYTES].into_boxed_slice());
    for space in selected {
        output = searcher
            .search_space(space, data_dir, output)
            .await
            .map_err(grep_error)?;
    }
    let bytes = &output.get_ref()[..output.position() as usize];
    Ok(GrepOutput {
        output: String::from_utf8_lossy(bytes).into_owned(),
    })
}

async fn refresh_changes(
    batch: ChangeBatch,
    watch_error: Option<String>,
    indexer: &mut Indexer,
    health: &watch::Sender<RuntimeHealth>,
    stopping: &watch::Receiver<bool>,
) {
    let mut errors = batch
        .error
        .into_iter()
        .chain(watch_error)
        .collect::<Vec<_>>();
    for change in batch.changes {
        if *stopping.borrow() {
            break;
        }
        match indexer
            .refresh(Some(&change.space), change.path.as_deref())
            .await
        {
            Ok(summary) => {
                if let Some(error) = refresh_error(&summary) {
                    errors.push(error);
                }
            }
            Err(error) => errors.push(format!("{error:#}")),
        }
    }
    if errors.is_empty() {
        set_health(health, None);
        return;
    }
    let message = errors.join("; ");
    tracing::error!(error = %message, "watched source refresh failed");
    set_health(health, Some(message));
}

fn refresh_error(summary: &RefreshSummary) -> Option<String> {
    summary.failures.first().map(|failure| {
        format!(
            "{} source operation(s) failed: {}",
            summary.failures.len(),
            failure.message
        )
    })
}

fn set_health(health: &watch::Sender<RuntimeHealth>, error: Option<String>) {
    health.send_replace(RuntimeHealth {
        ready: true,
        degraded: error.is_some(),
        last_error: error,
    });
}

fn grep_error(source: SearchError) -> OperationError {
    match source {
        SearchError::InvalidPattern(_) => OperationError::InvalidRequest {
            message: source.to_string(),
        },
        SearchError::Io(error) if error.kind() == ErrorKind::WriteZero => {
            OperationError::InvalidRequest {
                message: format!(
                    "grep output exceeds {MAX_GREP_BYTES} bytes; narrow the search"
                ),
            }
        }
        source => OperationError::Failed {
            source: source.into(),
        },
    }
}

fn index_error(source: IndexingError) -> OperationError {
    let invalid = matches!(&source, IndexingError::InvalidRequest { .. });
    let source = anyhow::Error::new(source);
    if invalid {
        return OperationError::InvalidRequest {
            message: source.to_string(),
        };
    }
    OperationError::Failed { source }
}
