//! Long-lived local hosting and discovery for shared knowledge operations.

pub(crate) mod operations;
mod transports;
mod watcher;

use std::fs::{self, OpenOptions};
use std::future::IntoFuture;
use std::io::{self, Write};
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use akuna_core::config::AppConfig;
use akuna_core::indexing::{Indexer, RefreshSummary, SearchHit};
use anyhow::{Context, Result, bail, ensure};
use reqwest::{Client, StatusCode};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

use operations::{IndexRequest, IndexRuntime, RuntimeHealth, SearchRequest};

// Loopback hosting is local by default; a zero port may be selected explicitly.
pub(crate) const DEFAULT_LISTEN: &str = "127.0.0.1:8000";
const DESCRIPTOR_FILENAME: &str = "serve.json";
const DESCRIPTOR_VERSION: u32 = 1;
const HEALTH_TIMEOUT: Duration = Duration::from_secs(2);
pub(crate) const INSTANCE_HEADER: &str = "x-service-instance";

/// Process identity and readiness shared by discovery and the HTTP adapter.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub(crate) struct ServiceHealth {
    pub(crate) instance_id: String,
    #[serde(flatten)]
    pub(crate) status: RuntimeHealth,
}

#[derive(Deserialize, Serialize)]
struct Endpoint {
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
        serde_json::to_writer(&mut file, endpoint)?;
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
    let runtime = IndexRuntime::start(config, snapshot).await?;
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
    listen: SocketAddr,
    snapshot: bool,
) -> Result<()> {
    ensure!(
        listen.ip().is_loopback(),
        "serve currently requires a loopback listening address"
    );
    let directory = config
        .index
        .data_dir
        .clone()
        .context("index storage directory is unresolved")?;
    let listener = TcpListener::bind(listen)
        .await
        .context("could not bind service listener")?;
    let address = listener.local_addr()?;
    let instance_id = format!(
        "{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    );
    let runtime = IndexRuntime::start(config, snapshot).await?;
    let endpoint = Endpoint {
        version: DESCRIPTOR_VERSION,
        url: format!("http://{address}"),
        instance_id: instance_id.clone(),
    };
    let registration = match Registration::publish(&directory, &endpoint) {
        Ok(registration) => registration,
        Err(error) => {
            runtime.shutdown().await?;
            return Err(error);
        }
    };
    let shutdown = CancellationToken::new();
    let client = runtime.client();
    let router = transports::router(
        client.clone(),
        instance_id,
        address,
        shutdown.clone(),
    );
    eprintln!(
        "Web: {0}/web\nHTTP API: {0}/api/openapi.json\nMCP: {0}/mcp",
        endpoint.url
    );
    tracing::info!(address = %address, "serving HTTP operations and MCP");
    let server = axum::serve(listener, router)
        .with_graceful_shutdown(shutdown.clone().cancelled_owned())
        .into_future();
    tokio::pin!(server);
    let completed = tokio::select! {
        result = &mut server => Some(result),
        () = termination(shutdown.clone()) => None,
        () = client.closed() => None,
    };
    shutdown.cancel();
    let (stopped, served) = match completed {
        Some(result) => (runtime.shutdown().await, result),
        None => tokio::join!(runtime.shutdown(), &mut server),
    };
    // Keep discovery visible until the worker has relinquished the index lease.
    drop(registration);
    served.context("service listener failed")?;
    stopped
}

async fn termination(shutdown: CancellationToken) {
    #[cfg(unix)]
    {
        let mut terminate = match tokio::signal::unix::signal(
            tokio::signal::unix::SignalKind::terminate(),
        ) {
            Ok(terminate) => terminate,
            Err(error) => {
                tracing::error!(%error, "could not register termination handler");
                return;
            }
        };
        tokio::select! {
            result = tokio::signal::ctrl_c() => {
                if let Err(error) = result { tracing::error!(%error, "interrupt handler failed"); }
            },
            _ = terminate.recv() => {},
            _ = shutdown.cancelled() => {},
        }
    }
    #[cfg(not(unix))]
    tokio::select! {
        result = tokio::signal::ctrl_c() => {
            if let Err(error) = result { tracing::error!(%error, "interrupt handler failed"); }
        },
        _ = shutdown.cancelled() => {},
    }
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
    pub(crate) async fn connect(config: Arc<AppConfig>) -> Result<Self> {
        let directory = config
            .index
            .data_dir
            .as_deref()
            .context("index storage directory is unresolved")?;
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(HEALTH_TIMEOUT)
            .build()?;
        if let Some(remote) =
            RemoteClient::discover(client.clone(), directory).await?
        {
            return Ok(Self::Remote(remote));
        }
        if let Some(indexer) = Indexer::try_open(Arc::clone(&config)).await? {
            return Ok(Self::Local(Box::new(indexer)));
        }
        // The service may have acquired its lease just before publishing discovery.
        if let Some(remote) = RemoteClient::discover(client, directory).await? {
            return Ok(Self::Remote(remote));
        }
        bail!(
            "index is in use; its service may still be starting or another indexing command is running"
        )
    }

    pub(crate) async fn search(
        self,
        request: SearchRequest,
    ) -> Result<Vec<SearchHit>> {
        match self {
            Self::Local(mut indexer) => indexer
                .search(&request.query, &request.options)
                .await
                .map_err(Into::into),
            Self::Remote(remote) => remote.post("/api/search", &request).await,
        }
    }

    pub(crate) async fn index(
        self,
        request: IndexRequest,
    ) -> Result<RefreshSummary> {
        match self {
            Self::Local(mut indexer) => indexer
                .refresh(request.space.as_deref(), request.path.as_deref())
                .await
                .map_err(Into::into),
            Self::Remote(remote) => {
                let response = remote
                    .client
                    .post(format!("{}/api/index", remote.endpoint.url))
                    .header(INSTANCE_HEADER, &remote.endpoint.instance_id)
                    .json(&request)
                    .send()
                    .await
                    .context("service indexing request failed")?;
                if response.status() == StatusCode::UNPROCESSABLE_ENTITY {
                    return response.json().await.context(
                        "invalid partial indexing response from service",
                    );
                }
                decode_response(response).await
            }
        }
    }
}

impl RemoteClient {
    async fn discover(
        client: Client,
        directory: &Path,
    ) -> Result<Option<Self>> {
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
            .timeout(HEALTH_TIMEOUT)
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
        Ok(Some(Self { client, endpoint }))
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
        let body = response
            .text()
            .await
            .context("could not read service error")?;
        bail!("service request returned {status}: {body}");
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
