//! Shared retained-index operations for live transports and source watching.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::thread::JoinHandle;
use std::time::Duration;

use akuna_core::config::AppConfig;
use akuna_core::indexing::{
    DEFAULT_PAGE_SIZE, FileMutation, Indexer, IndexingError, MAX_PAGE_SIZE,
    RefreshProgress, RefreshSummary, SearchHit, SearchOptions, SearchStats,
    SourceReader, SourceStatus, SpaceSummary,
};
use akuna_core::search::{GrepOptions, SearchError};
use anyhow::{Context, Result};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use tokio::sync::{Semaphore, mpsc, oneshot, watch};
use tokio::time::{Instant, sleep};

use crate::serve::access::Rights;
use crate::serve::watcher::{ChangeBatch, SourceWatcher};
use crate::serve::{Endpoint, RETRY_INTERVAL, Registration};

// Bound admission while synchronous model work occupies the retained owner.
const OPERATION_QUEUE_CAPACITY: usize = 32;
// Cap the combined output across Spaces, including one very large match.
const MAX_GREP_BYTES: usize = 1024 * 1024;
const MAX_CONTEXT_LINES: usize = 1000;
// Match the existing ML test/FFI stack budget for model loading and inference.
// One retained owner and one extraction lane, independent of request volume.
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

pub(super) fn page_size() -> u32 {
    DEFAULT_PAGE_SIZE
}

/// A page of retained files in one Space.
#[derive(clap::Args, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct FilesRequest {
    /// Name of the owning Space.
    #[arg(long)]
    pub(crate) space: String,
    /// Number of files to skip in path order.
    #[arg(long, default_value_t = 0)]
    #[serde(default)]
    pub(crate) offset: u32,
    /// Number of files to return (1 to 100).
    #[arg(long, default_value_t = page_size())]
    #[serde(default = "page_size")]
    #[schemars(range(min = 1, max = MAX_PAGE_SIZE))]
    pub(crate) limit: u32,
}

/// Exact file identity from a search result.
#[derive(clap::Args, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct FileRequest {
    /// Name of the owning Space.
    #[arg(long)]
    pub(crate) space: String,
    /// Space-relative path as returned by search.
    pub(crate) path: String,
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
    #[serde(flatten)]
    pub(crate) sources: SourceStatus,
    #[serde(skip)]
    availability: BTreeMap<String, SourceStatus>,
    pub(crate) last_error: Option<String>,
    #[serde(default)]
    pub(crate) progress: Option<RefreshProgress>,
    #[serde(default)]
    pub(crate) revision: u64,
    #[serde(skip)]
    revisions: BTreeMap<String, u64>,
    #[serde(skip)]
    pub(super) catalog: Option<Vec<SpaceSummary>>,
    #[serde(skip)]
    failed_spaces: BTreeSet<String>,
}

// Query SQLite only after a publication and never under the health lock.
fn published(health: &watch::Sender<RuntimeHealth>, owner: &Indexer) {
    let cached = {
        let current = health.borrow();
        if current.revisions == *owner.publication_revisions() {
            return;
        }
        current.catalog.is_some()
    };
    let catalog =
        cached
            .then(|| owner.catalog())
            .and_then(|result| match result {
                Ok(rows) => Some(rows),
                Err(error) => {
                    tracing::warn!(%error, "could not snapshot Space counts");
                    None
                }
            });
    let availability = owner.source_status();
    health.send_modify(|h| {
        h.catalog = catalog;
        match availability {
            Ok(value) => h.availability = value,
            Err(error) => {
                tracing::error!(%error,"could not read source status")
            }
        }
        h.revisions.clone_from(owner.publication_revisions());
        h.revision = h.revisions.values().sum();
    });
}

/// Admission, validation, or shared engine operation failure.
#[derive(Debug, thiserror::Error)]
pub(crate) enum OperationError {
    #[error("source access denied by Space policy or file type")]
    Forbidden,
    #[error("source file already exists")]
    Conflict,
    #[error("file or directory not found")]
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
type SearchResult = (Vec<SearchHit>, SearchStats);

enum Query {
    Read(Box<dyn FnOnce(&Indexer) + Send>),
    Search(
        SearchRequest,
        Option<Arc<Rights>>,
        oneshot::Sender<OperationResult<SearchResult>>,
    ),
}

enum Command {
    Grep(GrepRequest, oneshot::Sender<OperationResult<GrepOutput>>),
    Mutate(
        FileRequest,
        FileMutation,
        oneshot::Sender<OperationResult<RefreshSummary>>,
    ),
    Index(
        IndexRequest,
        oneshot::Sender<OperationResult<RefreshSummary>>,
    ),
}

/// Cloneable interface shared by HTTP, MCP and forwarded CLI requests.
#[derive(Clone)]
pub(crate) struct IndexClient {
    pub(super) rights: Option<Arc<Rights>>,
    pub(super) snapshot: bool,
    sources: Arc<OnceLock<SourceReader>>,
    live_reads: Arc<Semaphore>,
    requests: mpsc::Sender<Command>,
    reads: mpsc::Sender<Query>,
    health: watch::Receiver<RuntimeHealth>,
    stopping: watch::Receiver<bool>,
}

impl IndexClient {
    pub(super) fn require(
        &self,
        allowed: impl FnOnce(&Rights) -> bool,
    ) -> OperationResult<()> {
        if self.rights.as_ref().is_some_and(|rights| !allowed(rights)) {
            return Err(OperationError::Forbidden);
        }
        Ok(())
    }

    async fn receive<T>(
        &self,
        reply: oneshot::Receiver<OperationResult<T>>,
    ) -> OperationResult<T> {
        self.checked(reply.await.map_err(|_| OperationError::Unavailable)?)
    }

    fn checked<T>(&self, result: OperationResult<T>) -> OperationResult<T> {
        match result {
            Err(OperationError::Failed { source }) if self.rights.is_some() => {
                tracing::error!(error = %format!("{source:#}"), "shared operation failed");
                Err(OperationError::Failed {
                    source: anyhow::anyhow!("operation failed, see host log"),
                })
            }
            result => result,
        }
    }

    async fn refresh_result(
        &self,
        reply: oneshot::Receiver<OperationResult<RefreshSummary>>,
    ) -> OperationResult<RefreshSummary> {
        let mut summary = self.receive(reply).await?;
        if self.rights.is_some() {
            // The owner log retains full diagnostics, including absolute source paths.
            for failure in &mut summary.failures {
                failure.path.clear();
                failure.message = "source refresh failed, see host log".into();
            }
        }
        Ok(summary)
    }

    pub(super) async fn read_source<T: Send + 'static>(
        &self,
        read: impl FnOnce(&SourceReader) -> Result<T, IndexingError>
        + Send
        + 'static,
    ) -> OperationResult<T> {
        self.ensure_ready()?;
        let reader = self
            .sources
            .get()
            .cloned()
            .ok_or(OperationError::Forbidden)?;
        let permit = self
            .live_reads
            .clone()
            .try_acquire_owned()
            .map_err(|_| OperationError::Busy)?;
        let result = tokio::task::spawn_blocking(move || {
            let _permit = permit;
            read(&reader).map_err(index_error)
        })
        .await
        .map_err(|_| OperationError::Unavailable)?;
        self.checked(result)
    }

    pub(super) async fn read<T: Send + 'static>(
        &self,
        read: impl FnOnce(&Indexer) -> Result<T, IndexingError> + Send + 'static,
    ) -> OperationResult<T> {
        let (response, reply) = oneshot::channel();
        self.send(
            &self.reads,
            Query::Read(Box::new(move |indexer| {
                if !response.is_closed() {
                    let _ = response.send(read(indexer).map_err(index_error));
                }
            })),
        )?;
        self.receive(reply).await
    }

    pub(crate) fn health(&self) -> RuntimeHealth {
        let mut health = self.health.borrow().clone();
        if let Some(rights) = &self.rights {
            if health.progress.as_ref().is_some_and(|p| {
                p.space.as_ref().is_none_or(|s| !rights.indexed.contains(s))
            }) {
                health.progress = None;
            }
            if let Some(catalog) = &mut health.catalog {
                catalog.retain(|space| rights.indexed.contains(&space.name));
            }
            health.revision = rights
                .indexed
                .iter()
                .filter_map(|name| health.revisions.get(name))
                .sum();
            health.degraded =
                !health.failed_spaces.is_disjoint(&rights.indexed);
            health.last_error = health.degraded.then(|| "A visible Space failed to refresh. Check source access and the host log.".into());
        }
        for (name, status) in &health.availability {
            if self
                .rights
                .as_ref()
                .is_some_and(|rights| !rights.indexed.contains(name))
            {
                continue;
            }
            health.sources.skipped += status.skipped;
            health.sources.stale += status.stale;
            health.sources.failed += status.failed;
            for (reason, count) in &status.skip_reasons {
                *health
                    .sources
                    .skip_reasons
                    .entry(reason.clone())
                    .or_default() += count;
            }
        }
        if !self.snapshot && health.sources.stale + health.sources.failed > 0 {
            health.degraded = true;
            health.last_error.get_or_insert_with(|| {
                "Some files failed to refresh. Check the host log.".to_owned()
            });
        }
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
    ) -> OperationResult<SearchResult> {
        let (response, reply) = oneshot::channel();
        self.require(|r| {
            !r.indexed.is_empty()
                && request
                    .options
                    .space
                    .as_ref()
                    .is_none_or(|s| r.indexed.contains(s))
        })?;
        self.send(
            &self.reads,
            Query::Search(request, self.rights.clone(), response),
        )?;
        self.receive(reply).await
    }

    pub(crate) async fn grep(
        &self,
        request: GrepRequest,
    ) -> OperationResult<GrepOutput> {
        // Grep can follow filesystem aliases and disclose absolute source paths.
        if self.rights.is_some() {
            return Err(OperationError::Forbidden);
        }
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
        self.receive(reply).await
    }

    pub(crate) async fn index(
        &self,
        request: IndexRequest,
    ) -> OperationResult<RefreshSummary> {
        let (response, reply) = oneshot::channel();
        self.require(|r| {
            request
                .space
                .as_ref()
                .is_some_and(|s| r.refresh.contains(s))
        })?;
        self.admit(Command::Index(request, response))?;
        self.refresh_result(reply).await
    }

    pub(super) async fn mutate(
        &self,
        request: FileRequest,
        change: FileMutation,
    ) -> OperationResult<RefreshSummary> {
        let (response, reply) = oneshot::channel();
        self.require(|r| r.write.contains(&request.space))?;
        self.admit(Command::Mutate(request, change, response))?;
        self.refresh_result(reply).await
    }

    fn admit(&self, command: Command) -> OperationResult<()> {
        if self.snapshot {
            return Err(OperationError::InvalidRequest {
                message: "snapshot hosting has no live sources".into(),
            });
        }
        self.send(&self.requests, command)
    }

    fn send<T>(
        &self,
        queue: &mpsc::Sender<T>,
        command: T,
    ) -> OperationResult<()> {
        self.ensure_ready()?;
        queue.try_send(command).map_err(|error| match error {
            mpsc::error::TrySendError::Full(_) => OperationError::Busy,
            mpsc::error::TrySendError::Closed(_) => OperationError::Unavailable,
        })
    }

    fn ensure_ready(&self) -> OperationResult<()> {
        if *self.stopping.borrow() || self.requests.is_closed() {
            return Err(OperationError::Unavailable);
        }
        if !self.health.borrow().ready {
            return Err(OperationError::NotReady);
        }
        Ok(())
    }
}

/// Owns one model-retaining worker and its native source watcher.
pub(crate) struct IndexRuntime {
    client: IndexClient,
    stopping: watch::Sender<bool>,
    worker: Option<JoinHandle<Result<()>>>,
}

impl IndexRuntime {
    /// Storage, watches and reconciliation run on the retained owner.
    pub(super) fn start(
        config: Arc<AppConfig>,
        snapshot: bool,
        endpoint: Option<Endpoint>,
        exposed: Vec<String>,
    ) -> Result<Self> {
        anyhow::ensure!(
            !snapshot || Indexer::exists(&config.index),
            "snapshot hosting requires an existing index"
        );
        let (reads, queries) = mpsc::channel(OPERATION_QUEUE_CAPACITY);
        let (requests, receiver) = mpsc::channel(OPERATION_QUEUE_CAPACITY);
        let (health, status) = watch::channel(RuntimeHealth {
            ready: false,
            degraded: false,
            sources: SourceStatus::default(),
            availability: BTreeMap::new(),
            last_error: None,
            progress: Some(RefreshProgress::default()),
            revision: 0,
            revisions: BTreeMap::new(),
            catalog: None,
            failed_spaces: BTreeSet::new(),
        });
        let (stopping, stop) = watch::channel(false);
        let worker_stop = stop.clone();
        let sources = Arc::new(OnceLock::new());
        let live = sources.clone();
        let worker = std::thread::Builder::new()
            .name(format!("{}-index", crate::APP_NAME))
            .stack_size(INDEX_OWNER_STACK_BYTES)
            .spawn(move || {
                let runtime = tokio::runtime::Builder::new_multi_thread()
                    // Keep the time and I/O driver runnable during two concurrent extractions.
                    .worker_threads(3)
                    .thread_stack_size(INDEX_OWNER_STACK_BYTES)
                    .enable_all()
                    .build()
                    .context("could not create retained index executor")?;
                runtime.block_on(akuna_core::indexing::cached_models_only(run(
                    config,
                    snapshot,
                    receiver,
                    health,
                    worker_stop,
                    queries,
                    (endpoint, exposed, live),
                )))
            })
            .context("could not start retained index owner")?;
        Ok(Self {
            client: IndexClient {
                rights: None,
                sources,
                live_reads: Arc::new(Semaphore::new(OPERATION_QUEUE_CAPACITY)),
                snapshot,
                requests,
                reads,
                health: status,
                stopping: stop,
            },
            stopping,
            worker: Some(worker),
        })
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
    queries: mpsc::Receiver<Query>,
    (endpoint, exposed, live): (
        Option<Endpoint>,
        Vec<String>,
        Arc<OnceLock<SourceReader>>,
    ),
) -> Result<()> {
    let mut indexer = initialize(Arc::clone(&config), &stopping).await?;
    if *stopping.borrow() {
        return Ok(());
    }
    let shared = !exposed.is_empty();
    for name in exposed {
        indexer.verify_source_policy(&name)?;
    }
    let stop = stopping.clone();
    indexer.set_cancel_check(move || *stop.borrow());
    if *stopping.borrow() {
        return Ok(());
    }
    // Declaration order guarantees matching discovery disappears before the lease.
    let _registration = endpoint
        .as_ref()
        .map(|endpoint| {
            Registration::publish(
                config
                    .index
                    .data_dir
                    .as_deref()
                    .context("unresolved storage")?,
                endpoint,
            )
        })
        .transpose()?;
    let mut sources = SourceHealth {
        config: &config,
        health: &health,
        failures: BTreeMap::new(),
        queries,
    };
    if !snapshot {
        live.get_or_init(|| indexer.source_reader());
    }
    let catalog = (!snapshot).then(|| indexer.catalog()).transpose()?;
    let availability = indexer.source_status()?;
    health.send_modify(|h| {
        h.catalog = catalog;
        h.availability = availability;
        h.ready = true;
    });
    if *stopping.borrow() {
        return Ok(());
    }
    let mut watcher = if snapshot {
        None
    } else {
        let settings = Arc::clone(&config);
        let mut installing = tokio::task::spawn_blocking(move || {
            SourceWatcher::start(&settings)
        });
        loop {
            tokio::select! {
                result = &mut installing => break Some(result??),
                Some(query) = sources.queries.recv(), if !*stopping.borrow() => {
                    execute_query(query, &mut indexer, &health).await;
                }
            }
        }
    };
    let pending = watcher.as_ref().map(SourceWatcher::pending);
    if let Some(watcher) = &watcher {
        // Keep preparation errors and publication counts local to each hosted Space.
        let scopes = if shared {
            config
                .index
                .spaces
                .iter()
                .map(|s| Some(s.name.as_str()))
                .collect::<Vec<_>>()
        } else {
            vec![None]
        };
        for scope in scopes {
            match sources.scan(&mut indexer, scope, None).await {
                Ok(summary) => {
                    sources.record(scope, None, &summary);
                    sources.publish(Some(watcher), None);
                }
                Err(_) if *stopping.borrow() => return Ok(()),
                Err(error) => {
                    tracing::error!(%error, "initial refresh failed");
                    sources.publish(Some(watcher), Some(format!("{error:#}")));
                }
            }
        }
    } else {
        sources.publish(None, None);
    }
    let retry_period = Duration::from_secs(30);
    let mut retry_failed =
        tokio::time::interval_at(Instant::now() + retry_period, retry_period);
    retry_failed
        .set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut ignore_check = tokio::time::interval(Duration::from_secs(2));
    ignore_check
        .set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        if *stopping.borrow() {
            break;
        }
        tokio::select! {
            _ = retry_failed.tick(), if watcher.is_some() => {
                if let Some(watcher) = &watcher {
                    watcher.retry_failed(sources.failures.iter().filter_map(
                        |((name, _), (_, incomplete))| incomplete.then_some(name).cloned()
                    ));
                }
            }
            _ = ignore_check.tick(), if watcher.is_some() => {
                if let Some(watcher) = &mut watcher {
                    watcher.check_ancestor_ignores();
                }
            }
            changed = stopping.changed() => {
                if changed.is_err() || *stopping.borrow() { break; }
            }
            Some(query) = sources.queries.recv() => {
                if !*stopping.borrow() {
                    execute_query(query, &mut indexer, &health).await;
                }
            }
            command = requests.recv() => {
                if *stopping.borrow() { break; }
                let Some(command) = command else { break; };
                execute(command, &mut indexer, &mut sources, watcher.as_ref()).await;
            }
            Some(mut changes) = async {
                let pending = pending.as_ref()?;
                pending.notified().await;
                Some(pending.take())
            } => {
                let Some(watcher) = &mut watcher else { continue };
                if let Err(error) = watcher.reconcile_changes(&mut changes) {
                    tracing::error!(%error, "watch registration failed");
                }
                refresh_changes(changes, watcher, &mut indexer, &mut sources, &stopping).await;
            }
        }
    }
    health.send_modify(|h| h.ready = false);
    requests.close();
    drop(watcher);
    // Dropping queued replies wakes callers with Unavailable without running work.
    while requests.try_recv().is_ok() {}
    Ok(())
}

async fn initialize(
    config: Arc<AppConfig>,
    stopping: &watch::Receiver<bool>,
) -> Result<Indexer> {
    // Give a short-lived CLI reader time to release the lease at startup.
    let deadline = Instant::now() + Duration::from_millis(500);
    loop {
        anyhow::ensure!(!*stopping.borrow(), "startup interrupted");
        if let Some(indexer) = Indexer::try_open(Arc::clone(&config)).await? {
            return Ok(indexer);
        }
        anyhow::ensure!(
            Instant::now() < deadline,
            "index already has an owner; connect to its running service or wait for it to finish"
        );
        sleep(RETRY_INTERVAL).await;
    }
}

async fn execute_query(
    query: Query,
    indexer: &mut Indexer,
    health: &watch::Sender<RuntimeHealth>,
) {
    match query {
        Query::Read(read) => read(indexer),
        Query::Search(request, rights, reply) => {
            if reply.is_closed() {
                return;
            }
            let result = indexer
                .search_in(
                    &request.query,
                    &request.options,
                    rights.as_ref().map(|r| &r.indexed),
                )
                .await
                .map_err(index_error);
            published(health, indexer);
            if let Err(OperationError::Failed { source }) = &result {
                health.send_modify(|h| {
                    h.degraded = true;
                    h.last_error = Some(format!("{source:#}"));
                });
            }
            let _ = reply.send(result);
        }
    }
}

async fn execute(
    command: Command,
    indexer: &mut Indexer,
    sources: &mut SourceHealth<'_>,
    watcher: Option<&SourceWatcher>,
) {
    match command {
        Command::Grep(request, reply) => {
            if reply.is_closed() {
                return;
            }
            let result = grep(request, indexer).await;
            let _ = reply.send(result);
        }
        Command::Mutate(request, change, reply) => {
            if reply.is_closed() {
                return;
            }
            let result = indexer
                .mutate_file(&request.space, &request.path, change)
                .await
                .map_err(index_error);
            published(sources.health, indexer);

            if let Ok(summary) = &result {
                sources.record(
                    Some(&request.space),
                    Some(Path::new(&request.path)),
                    summary,
                );
                sources.publish(watcher, None);
            }
            let _ = reply.send(result);
        }
        Command::Index(request, reply) => {
            if reply.is_closed() {
                return;
            }
            let result = sources
                .scan(
                    indexer,
                    request.space.as_deref(),
                    request.path.as_deref(),
                )
                .await
                .map_err(index_error);
            match &result {
                Ok(summary) => {
                    sources.record(
                        request.space.as_deref(),
                        request.path.as_deref(),
                        summary,
                    );
                    sources.publish(watcher, None);
                }
                Err(OperationError::InvalidRequest { .. }) => {}
                Err(error) => sources.publish(watcher, Some(error.to_string())),
            }
            let _ = reply.send(result);
        }
    }
}

async fn grep(
    request: GrepRequest,
    indexer: &Indexer,
) -> OperationResult<GrepOutput> {
    let output = Cursor::new(vec![0_u8; MAX_GREP_BYTES].into_boxed_slice());
    let output = indexer
        .grep(request.space.as_deref(), &request.options, output)
        .await
        .map_err(grep_error)?;
    let bytes = &output.get_ref()[..output.position() as usize];
    Ok(GrepOutput {
        output: String::from_utf8_lossy(bytes).into_owned(),
    })
}

async fn refresh_changes(
    batch: ChangeBatch,
    watcher: &SourceWatcher,
    indexer: &mut Indexer,
    sources: &mut SourceHealth<'_>,
    stopping: &watch::Receiver<bool>,
) {
    let mut errors = batch.error.into_iter().collect::<Vec<_>>();
    for change in batch.changes {
        if *stopping.borrow() {
            break;
        }
        match sources
            .scan(indexer, Some(&change.space), change.path.as_deref())
            .await
        {
            Ok(summary) => sources.record(
                Some(&change.space),
                change.path.as_deref(),
                &summary,
            ),
            Err(error) => errors.push(format!("{error:#}")),
        }
    }
    let error = (!errors.is_empty()).then(|| errors.join("; "));
    if let Some(message) = &error {
        tracing::error!(error = %message, "watched source refresh failed");
    }
    sources.publish(Some(watcher), error);
}

// A successful scoped refresh can only clear failures inside that scope.
// The worker owns this state so watcher and client requests see the same history.
struct SourceHealth<'a> {
    config: &'a AppConfig,
    health: &'a watch::Sender<RuntimeHealth>,
    failures: BTreeMap<(String, PathBuf), (String, bool)>,
    queries: mpsc::Receiver<Query>,
}

impl SourceHealth<'_> {
    async fn scan(
        &mut self,
        indexer: &mut Indexer,
        space: Option<&str>,
        path: Option<&Path>,
    ) -> Result<RefreshSummary, IndexingError> {
        let health = self.health;
        let catalog = indexer.catalog();
        health.send_modify(|h| {
            h.catalog = catalog.ok();
            h.progress = Some(RefreshProgress {
                space: space.map(str::to_owned),
                ..Default::default()
            })
        });
        let result = indexer
            .refresh_with_progress(space, path, async |owner, progress| {
                published(health, owner);
                health.send_modify(|h| h.progress = Some(progress.clone()));
                // At most one retained read per checkpoint. Mutations stay queued.
                if let Ok(query) = self.queries.try_recv() {
                    execute_query(query, owner, health).await;
                }
            })
            .await;
        if let Err(IndexingError::Operation { source }) = &result {
            for root in &self.config.index.spaces {
                if space.is_none_or(|name| name == root.name) {
                    self.failures.insert(
                        (
                            root.name.clone(),
                            root.path
                                .join(path.unwrap_or_else(|| Path::new(""))),
                        ),
                        (source.to_string(), true),
                    );
                }
            }
        }
        published(health, indexer);

        health.send_modify(|h| {
            h.progress = None;
            h.catalog = None;
        });
        result
    }

    fn record(
        &mut self,
        space: Option<&str>,
        path: Option<&Path>,
        summary: &RefreshSummary,
    ) {
        if let Some(space) = space {
            let scope = summary.archive_scope.as_deref().or(path).and_then(
                |relative| {
                    self.config
                        .index
                        .spaces
                        .iter()
                        .find(|source| source.name == space)
                        .map(|source| source.path.join(relative))
                },
            );
            self.failures.retain(|(name, file), _| {
                name != space
                    || scope
                        .as_ref()
                        .is_some_and(|root| !file.starts_with(root))
            });
        } else {
            self.failures.clear();
        }
        for failure in &summary.failures {
            self.failures.insert(
                (failure.space.clone(), PathBuf::from(&failure.path)),
                (failure.message.clone(), failure.incomplete),
            );
        }
    }

    fn publish(&self, watcher: Option<&SourceWatcher>, error: Option<String>) {
        let error =
            error.or_else(|| watcher.and_then(SourceWatcher::last_error));
        let error = error.or_else(|| {
            self.failures.first_key_value().map(|((space, path), (message, _))| {
                format!("{} unresolved source failure(s). {space} at {}: {message}", self.failures.len(), path.display())
            })
        });
        self.health.send_modify(|health| {
            health.ready = true;
            health.degraded = error.is_some();
            health.last_error = error;
            health.progress = None;
            health.failed_spaces =
                self.failures.keys().map(|(name, _)| name.clone()).collect();
            if let Some(watcher) = watcher {
                health
                    .failed_spaces
                    .extend(watcher.failed_spaces.iter().cloned());
            }
        });
    }
}

fn grep_error(source: SearchError) -> OperationError {
    match source {
        SearchError::Index(error) => index_error(error),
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
    if let IndexingError::Source(error) = &source {
        match error.kind() {
            ErrorKind::PermissionDenied | ErrorKind::NotADirectory | ErrorKind::IsADirectory => return OperationError::Forbidden,
            ErrorKind::AlreadyExists => return OperationError::Conflict,
            ErrorKind::NotFound => return OperationError::NotFound,
            ErrorKind::InvalidInput => return OperationError::InvalidRequest {
                message: "expected a Space-relative path with ordinary slash-separated components".into(),
            },
            _ => {}
        }
    }
    let invalid = matches!(&source, IndexingError::InvalidRequest { .. });
    let source = anyhow::Error::new(source);
    if invalid {
        return OperationError::InvalidRequest {
            message: source.to_string(),
        };
    }
    OperationError::Failed { source }
}
