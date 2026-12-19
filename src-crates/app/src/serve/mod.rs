//! Long-lived local hosting and discovery for shared knowledge operations.

mod access;
mod browser;
mod listeners;
pub(crate) mod operations;
mod shared;
#[cfg(test)]
mod tests;
mod transports;
mod watcher;

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use akuna_core::config::AppConfig;
use akuna_core::indexing::{
    FileContent, FileSummary, Indexer, RefreshSummary, SearchHit, SpaceSummary,
};
use anyhow::{Context, Result, bail, ensure};
use reqwest::{Client, StatusCode};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use tokio::time::{Instant, sleep};
use tokio_util::sync::CancellationToken;

use operations::{
    FileRequest, FilesRequest, IndexRequest, IndexRuntime, RuntimeHealth,
    SearchRequest,
};

const DESCRIPTOR_FILENAME: &str = "serve.json";
const DESCRIPTOR_VERSION: u32 = 3;
const CONNECT_BUDGET: Duration = Duration::from_secs(2);
const RETRY_INTERVAL: Duration = Duration::from_millis(20);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(300);
pub(crate) const INSTANCE_HEADER: &str = "x-service-instance";

/// Process identity and readiness shared by discovery and the HTTP adapter.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub(crate) struct ServiceHealth {
    pub(crate) instance_id: String,
    #[serde(flatten)]
    pub(crate) status: RuntimeHealth,
}

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Endpoint {
    index: serde_json::Value,
    version: u32,
    url: String,
    instance_id: String,
}

struct Registration {
    path: PathBuf,
    instance_id: String,
}

struct TemporaryFile(PathBuf);

impl Drop for TemporaryFile {
    fn drop(&mut self) {
        remove_file(&self.0);
    }
}

impl Registration {
    fn publish(directory: &Path, endpoint: &Endpoint) -> Result<Self> {
        let path = directory.join(DESCRIPTOR_FILENAME);
        let temporary_path =
            path.with_extension(format!("{}.tmp", endpoint.instance_id));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary_path)
            .context("could not create service discovery metadata")?;
        let temporary = TemporaryFile(temporary_path);
        serde_json::to_writer_pretty(&mut file, endpoint)?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary.0, &path)
            .context("could not publish service discovery metadata")?;
        Ok(Self {
            path,
            instance_id: endpoint.instance_id.clone(),
        })
    }
}

impl Drop for Registration {
    fn drop(&mut self) {
        if read_endpoint(&self.path).is_ok_and(|endpoint| {
            endpoint.is_some_and(|endpoint| {
                endpoint.instance_id == self.instance_id
            })
        }) {
            remove_file(&self.path);
        }
    }
}

fn remove_file(path: &Path) {
    if let Err(error) = fs::remove_file(path)
        && error.kind() != io::ErrorKind::NotFound
    {
        tracing::warn!(path = %path.display(), %error, "could not remove service discovery metadata");
    }
}

/// Hosts the same MCP tools for clients that launch a child process.
pub(crate) async fn stdio(
    config: Arc<AppConfig>,
    snapshot: bool,
) -> Result<()> {
    let runtime = IndexRuntime::start(config, snapshot, None, Vec::new())?;
    let client = runtime.client();
    let result = tokio::select! {
        result = transports::stdio(client.clone()) => result,
        () = client.closed() => Err(anyhow::anyhow!("index worker stopped")),
    };
    runtime.shutdown().await?;
    result
}

/// Runs HTTP and MCP with one model-owning runtime until graceful shutdown.
pub(crate) async fn run(
    config: Arc<AppConfig>,
    listen: Option<SocketAddr>,
    snapshot: bool,
    policy: Option<&Path>,
) -> Result<()> {
    let shutdown = CancellationToken::new();
    let signals = signals(&shutdown)?;
    let instance_id = format!(
        "{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    );
    let shared = policy
        .map(|path| shared::Broker::load(path, &config.index))
        .transpose()?;
    let resource = shared.as_ref().map(shared::Broker::resource);
    let bindings = tokio::select! {
        result = listeners::Listeners::open(&config.server, listen, resource) => result?,
        () = shutdown.cancelled() => return Ok(()),
    };
    let endpoint = match (resource, bindings.local) {
        (None, Some(address)) => Some(Endpoint {
            index: serde_json::to_value(&config.index)?,
            version: DESCRIPTOR_VERSION,
            url: format!("http://{address}"),
            instance_id: instance_id.clone(),
        }),
        _ => None,
    };
    let runtime = IndexRuntime::start(
        Arc::clone(&config),
        snapshot,
        endpoint,
        shared
            .as_ref()
            .map(shared::Broker::exposed)
            .unwrap_or_default(),
    )?;
    let client = runtime.client();
    let router = match shared {
        Some(broker) => shared::router(
            broker,
            client.clone(),
            instance_id,
            bindings.allowed,
            config,
            shutdown.clone(),
        ),
        None => transports::router(
            client.clone(),
            instance_id,
            bindings.allowed,
            &config.index,
            shutdown.clone(),
        ),
    };
    for socket in &bindings.sockets {
        eprintln!("Listening: http://{}", socket.local_addr()?);
    }
    eprintln!(
        "Web: {0}/web\nHTTP API: {0}/api/openapi.json\nMCP: {0}/mcp",
        bindings.advertised
    );
    let servers = listeners::serve(bindings.sockets, router, shutdown.clone());
    let stop = async {
        tokio::select! {
            () = shutdown.cancelled() => {},
            () = client.closed() => shutdown.cancel(),
        }
        runtime.shutdown().await
    };
    let (served, stopped) = tokio::join!(servers, stop);
    signals.await?;
    served?;
    stopped
}

fn signals(
    shutdown: &CancellationToken,
) -> Result<tokio::task::JoinHandle<()>> {
    let shutdown = shutdown.clone();
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut interrupt = signal(SignalKind::interrupt())?;
        let mut terminate = signal(SignalKind::terminate())?;
        Ok(tokio::spawn(async move {
            tokio::select! {
                _ = interrupt.recv() => {},
                _ = terminate.recv() => {},
                _ = shutdown.cancelled() => return,
            }
            shutdown.cancel();
        }))
    }
    #[cfg(not(unix))]
    Ok(tokio::spawn(async move {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => shutdown.cancel(),
            _ = shutdown.cancelled() => {}
        }
    }))
}

/// A CLI operation either reuses a live runtime or acquires its own index lease.
pub(crate) enum CommandTarget {
    Local(Box<Indexer>),
    Remote(RemoteClient),
}

pub(crate) struct RemoteClient {
    client: Client,
    endpoint: Endpoint,
}

impl CommandTarget {
    async fn connect(
        config: &Arc<AppConfig>,
        deadline: Instant,
        create: bool,
    ) -> Result<Self> {
        let directory = config
            .index
            .data_dir
            .as_deref()
            .context("index storage directory is unresolved")?;
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(CONNECT_BUDGET)
            .timeout(REQUEST_TIMEOUT)
            .build()?;
        loop {
            // A transient owner can release the lease or publish a service.
            let remaining = deadline.saturating_duration_since(Instant::now());
            let busy = match RemoteClient::discover(
                client.clone(),
                directory,
                config,
                remaining,
            )
            .await?
            {
                Some((remote, true)) => return Ok(Self::Remote(remote)),
                Some((_, false)) => "index service is still initializing",
                None => {
                    ensure!(
                        create || Indexer::exists(&config.index),
                        "No saved index found. Run `{} index` first.",
                        crate::APP_NAME
                    );
                    if let Some(indexer) =
                        Indexer::try_open(Arc::clone(config)).await?
                    {
                        return Ok(Self::Local(Box::new(indexer)));
                    }
                    "index is in use; timed out waiting for its owner"
                }
            };
            ensure!(Instant::now() + RETRY_INTERVAL < deadline, busy);
            sleep(RETRY_INTERVAL).await;
        }
    }

    /// Rediscover once if the service shuts down between health and a read.
    pub(crate) async fn read<T>(
        config: Arc<AppConfig>,
        read: impl AsyncFn(Self) -> Result<T>,
    ) -> Result<T> {
        let deadline = Instant::now() + CONNECT_BUDGET;
        let target = Self::connect(&config, deadline, false).await?;
        let remote = matches!(target, Self::Remote(_));
        let result = read(target).await;
        if remote
            && Instant::now() + RETRY_INTERVAL < deadline
            && let Err(error) = &result
            && let Some(cause) = error.downcast_ref::<reqwest::Error>()
            && (cause.is_request()
                || cause.is_body()
                || cause.status() == Some(StatusCode::SERVICE_UNAVAILABLE))
        {
            tracing::debug!(%error, "rediscovering after interrupted service read");
            sleep(RETRY_INTERVAL).await;
            return read(Self::connect(&config, deadline, false).await?).await;
        }
        result
    }

    pub(crate) async fn search(
        self,
        request: &SearchRequest,
    ) -> Result<Vec<SearchHit>> {
        match self {
            Self::Local(mut indexer) => indexer
                .search(&request.query, &request.options)
                .await
                .map_err(Into::into),
            Self::Remote(remote) => {
                remote.post("/api/index/search", request).await
            }
        }
    }

    pub(crate) async fn file(
        self,
        request: &FileRequest,
    ) -> Result<FileContent> {
        match self {
            Self::Local(indexer) => indexer
                .file(&request.space, &request.path)?
                .context("indexed file not found"),
            Self::Remote(remote) => {
                remote.get("/api/index/text", request).await
            }
        }
    }

    pub(crate) async fn catalog(self) -> Result<Vec<SpaceSummary>> {
        match self {
            Self::Local(indexer) => Ok(indexer.catalog()?),
            Self::Remote(remote) => remote.get("/api/spaces", &()).await,
        }
    }

    pub(crate) async fn files(
        self,
        request: &FilesRequest,
    ) -> Result<Vec<FileSummary>> {
        match self {
            Self::Local(indexer) => Ok(indexer.files(
                &request.space,
                request.offset,
                request.limit,
            )?),
            Self::Remote(remote) => {
                remote.get("/api/index/files", request).await
            }
        }
    }

    pub(crate) async fn index(
        config: Arc<AppConfig>,
        request: IndexRequest,
    ) -> Result<RefreshSummary> {
        let stop = CancellationToken::new();
        let signals = signals(&stop)?;
        let result = Self::refresh(config, request, &stop).await;
        stop.cancel();
        signals.await?;
        result
    }

    async fn refresh(
        config: Arc<AppConfig>,
        request: IndexRequest,
        stop: &CancellationToken,
    ) -> Result<RefreshSummary> {
        // Never replay a refresh once dispatched, even if its reply is lost.
        let target = tokio::select! {
            result = Self::connect(&config, Instant::now() + CONNECT_BUDGET, true) => result?,
            () = stop.cancelled() => bail!("indexing interrupted"),
        };
        match target {
            Self::Local(mut indexer) => {
                let cancellation = stop.clone();
                indexer.set_cancel_check(move || cancellation.is_cancelled());
                let mut last = Instant::now();
                indexer.refresh_with_progress(request.space.as_deref(), request.path.as_deref(),
                    async |_, progress| {
                        if last.elapsed() >= Duration::from_secs(1) {
                            eprintln!("{}: {:?}, {} entries visited, {} files processed, {} chunks embedded", progress.space.as_deref().unwrap_or_default(), progress.phase, progress.visited, progress.processed, progress.embedded);
                            last = Instant::now();
                        }
                    }).await.map_err(Into::into)
            }
            Self::Remote(remote) => {
                let refresh = async {
                    let response = remote.client
                        .post(format!("{}/api/index/refresh", remote.endpoint.url))
                        .header(INSTANCE_HEADER, &remote.endpoint.instance_id)
                        .json(&request)
                        .send().await.context("service indexing request failed; refresh may still complete")?;
                    if response.status() == StatusCode::UNPROCESSABLE_ENTITY {
                        return response.json().await.context(
                            "invalid partial indexing response from service",
                        );
                    }
                    decode_response(response).await
                };
                tokio::select! {
                    result = refresh => result,
                    () = stop.cancelled() => bail!("stopped waiting, remote refresh may still complete"),
                }
            }
        }
    }
}

impl RemoteClient {
    async fn discover(
        client: Client,
        directory: &Path,
        config: &AppConfig,
        remaining: Duration,
    ) -> Result<Option<(Self, bool)>> {
        let Some(endpoint) =
            read_endpoint(&directory.join(DESCRIPTOR_FILENAME))?
        else {
            return Ok(None);
        };
        if endpoint.version != DESCRIPTOR_VERSION
            || !local_endpoint(&endpoint.url)
        {
            tracing::debug!("ignoring incompatible service discovery metadata");
            return Ok(None);
        }
        let response = match client
            .get(format!("{}/health", endpoint.url))
            .timeout(remaining)
            .send()
            .await
        {
            Ok(response) => response,
            Err(error) => {
                tracing::debug!(%error, "service discovery endpoint is unreachable");
                return Ok(None);
            }
        };
        if !response.status().is_success() {
            return Ok(None);
        }
        let health = match response.json::<ServiceHealth>().await {
            Ok(health) => health,
            Err(error) => {
                tracing::debug!(%error, "service discovery endpoint is stale");
                return Ok(None);
            }
        };
        if health.instance_id != endpoint.instance_id {
            return Ok(None);
        }
        ensure!(
            endpoint.index == serde_json::to_value(&config.index)?,
            "index configuration differs from the running service; restart the service to apply changes"
        );
        Ok(Some((Self { client, endpoint }, health.status.ready)))
    }

    async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &impl Serialize,
    ) -> Result<T> {
        let response = self
            .client
            .get(format!("{}{path}", self.endpoint.url))
            .header(INSTANCE_HEADER, &self.endpoint.instance_id)
            .query(query)
            .send()
            .await
            .context("service request failed")?;
        decode_response(response).await
    }

    async fn post<T: DeserializeOwned>(
        &self,
        path: &str,
        request: &impl Serialize,
    ) -> Result<T> {
        let response = self
            .client
            .post(format!("{}{path}", self.endpoint.url))
            .header(INSTANCE_HEADER, &self.endpoint.instance_id)
            .json(request)
            .send()
            .await
            .context("service request failed")?;
        decode_response(response).await
    }
}

async fn decode_response<T: DeserializeOwned>(
    response: reqwest::Response,
) -> Result<T> {
    let status = response.status();
    if !status.is_success() {
        let failure = response.error_for_status_ref().err();
        let body = response
            .text()
            .await
            .context("could not read service error")?;
        let message = format!("service request returned {status}: {body}");
        if let Some(error) = failure {
            return Err(error.without_url()).context(message);
        }
        bail!(message);
    }
    response.json().await.context("invalid service response")
}

fn local_endpoint(value: &str) -> bool {
    let Ok(url) = reqwest::Url::parse(value) else {
        return false;
    };
    url.scheme() == "http"
        && url.username().is_empty()
        && url.password().is_none()
        && url.query().is_none()
        && url.fragment().is_none()
        && url.path() == "/"
        && url
            .host_str()
            .and_then(|host| {
                host.trim_start_matches('[')
                    .trim_end_matches(']')
                    .parse::<IpAddr>()
                    .ok()
            })
            .is_some_and(|address| address.is_loopback())
}

fn read_endpoint(path: &Path) -> Result<Option<Endpoint>> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(None);
        }
        Err(error) => {
            return Err(error)
                .context("could not read service discovery metadata");
        }
    };
    match serde_json::from_slice(&bytes) {
        Ok(endpoint) => Ok(Some(endpoint)),
        Err(error) => {
            tracing::debug!(%error, "ignoring malformed service discovery metadata");
            Ok(None)
        }
    }
}
