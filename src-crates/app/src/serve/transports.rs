//! HTTP and MCP adapters over the same long-lived application operations.

use std::net::SocketAddr;
use std::sync::Arc;

mod spec;

use akuna_core::indexing::{
    ChunkContent, FileContent, FileSummary, Indexer, SearchHit, SpaceSummary,
};
use axum::extract::{
    DefaultBodyLimit, Query, Request, State,
    rejection::{JsonRejection, QueryRejection},
};
use axum::http::{HeaderMap, HeaderName, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{
    CallToolResult, Implementation, ServerCapabilities, ServerConfig,
};
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService,
    session::local::LocalSessionManager,
};
use rmcp::{
    ErrorData, ServerHandler, ServiceExt, tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

use crate::serve::operations::{
    GrepOutput, GrepRequest, IndexClient, IndexRequest, OperationError,
    SearchRequest,
};
use crate::serve::{INSTANCE_HEADER, ServiceHealth};

// Match the SDK's default request budget across both transport adapters.
const MAX_REQUEST_BODY_BYTES: usize = 4 * 1024 * 1024;
const HTTP_DEFAULT_PORT: u16 = 80;

struct TransportState {
    client: IndexClient,
    instance_id: String,
    authorities: Vec<String>,
    origins: Vec<String>,
    shutdown: CancellationToken,
}

pub(super) async fn stdio(client: IndexClient) -> anyhow::Result<()> {
    let server = McpAdapter { client }
        .serve(rmcp::transport::stdio())
        .await?;
    if let rmcp::service::QuitReason::JoinError(error) =
        server.waiting().await?
    {
        return Err(error.into());
    }
    Ok(())
}

/// Builds both network interfaces around one shared runtime handle.
pub(crate) fn router(
    client: IndexClient,
    instance_id: String,
    address: SocketAddr,
    shutdown: CancellationToken,
) -> Router {
    let authorities = loopback_authorities(address);
    let origins = authorities
        .iter()
        .map(|authority| format!("http://{authority}"))
        .collect::<Vec<_>>();
    let mcp_client = client.clone();
    let config = StreamableHttpServerConfig::default()
        .with_allowed_hosts(authorities.clone())
        .with_allowed_origins(origins.clone())
        .with_json_response(true)
        .with_max_request_body_bytes(MAX_REQUEST_BODY_BYTES)
        .with_cancellation_token(shutdown.child_token());
    let mcp = StreamableHttpService::new(
        move || {
            Ok(McpAdapter {
                client: mcp_client.clone(),
            })
        },
        LocalSessionManager::default().into(),
        config,
    );
    let state = Arc::new(TransportState {
        client,
        instance_id,
        authorities,
        origins,
        shutdown,
    });
    let routes = if state.client.snapshot {
        Router::new()
    } else {
        Router::new()
            .route("/api/grep", post(grep))
            .route("/api/index", post(index))
    };
    routes
        .route("/web", get(web))
        .route("/api/openapi.json", get(spec::openapi))
        .route("/api/knowledge/sources", get(sources))
        .route("/api/knowledge/metrics", get(metrics))
        .route("/api/knowledge/files", get(files))
        .route("/api/knowledge/files/content", get(file_content))
        .route("/api/knowledge/chunks", get(chunks))
        .route("/health", get(health))
        .route("/api/search", post(search))
        .nest_service("/mcp", mcp)
        .layer(DefaultBodyLimit::max(MAX_REQUEST_BODY_BYTES))
        .layer(middleware::from_fn_with_state(state.clone(), guard))
        .with_state(state)
}

fn loopback_authorities(address: SocketAddr) -> Vec<String> {
    let port = address.port();
    let hosts = ["localhost", "127.0.0.1", "[::1]"];
    let mut authorities = hosts
        .iter()
        .map(|host| format!("{host}:{port}"))
        .collect::<Vec<_>>();
    if port == HTTP_DEFAULT_PORT {
        authorities.extend(hosts.into_iter().map(str::to_owned));
        authorities.push(address.ip().to_string());
    }
    authorities.push(address.to_string());
    authorities.sort();
    authorities.dedup();
    authorities
}

async fn guard(
    State(state): State<Arc<TransportState>>,
    request: Request,
    next: Next,
) -> Response {
    if !allowed_header(
        request.headers(),
        header::HOST,
        &state.authorities,
        true,
    ) || !allowed_header(
        request.headers(),
        header::ORIGIN,
        &state.origins,
        false,
    ) {
        return ApiError::new(
            StatusCode::FORBIDDEN,
            "request origin or host is not allowed",
        )
        .into_response();
    }
    if !allowed_header(
        request.headers(),
        HeaderName::from_static(INSTANCE_HEADER),
        std::slice::from_ref(&state.instance_id),
        false,
    ) {
        return ApiError::new(
            StatusCode::CONFLICT,
            "server instance has changed",
        )
        .into_response();
    }
    if state.shutdown.is_cancelled() {
        return ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "server is shutting down",
        )
        .into_response();
    }
    let mut response = next.run(request).await;
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("no-store"),
    );
    response
}

async fn web() -> impl IntoResponse {
    (
        [(
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'",
        )],
        Html(include_str!("web.html").replace("__APP_NAME__", crate::APP_NAME)),
    )
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct FilesRequest {
    space: String,
    #[serde(default)]
    offset: u32,
    #[serde(default = "page_size")]
    #[schemars(range(min = 1, max = 100))]
    limit: u32,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct FileRequest {
    space: String,
    path: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ChunksRequest {
    space: String,
    path: String,
    #[serde(default)]
    offset: u32,
    #[serde(default = "page_size")]
    #[schemars(range(min = 1, max = 100))]
    limit: u32,
}

fn page_size() -> u32 {
    30
}

#[derive(Serialize, JsonSchema)]
struct Metrics {
    spaces: usize,
    files: i64,
    chunks: i64,
}

impl IndexClient {
    async fn files(
        &self,
        request: FilesRequest,
    ) -> Result<Vec<FileSummary>, OperationError> {
        self.read(move |index| {
            index.files(&request.space, request.offset, request.limit)
        })
        .await
    }

    async fn file(
        &self,
        request: FileRequest,
    ) -> Result<FileContent, OperationError> {
        self.read(move |index| index.file(&request.space, &request.path))
            .await?
            .ok_or(OperationError::NotFound)
    }

    async fn chunks(
        &self,
        request: ChunksRequest,
    ) -> Result<Vec<ChunkContent>, OperationError> {
        self.read(move |index| {
            index.chunks(
                &request.space,
                &request.path,
                request.offset,
                request.limit,
            )
        })
        .await
    }

    async fn metrics(&self) -> Result<Metrics, OperationError> {
        let catalog = self.read(Indexer::catalog).await?;
        Ok(Metrics {
            spaces: catalog.len(),
            files: catalog.iter().map(|space| space.files).sum(),
            chunks: catalog.iter().map(|space| space.chunks).sum(),
        })
    }
}

async fn sources(
    State(state): State<Arc<TransportState>>,
) -> Result<Json<Vec<SpaceSummary>>, ApiError> {
    state
        .client
        .read(Indexer::catalog)
        .await
        .map(Json)
        .map_err(ApiError::operation)
}

async fn metrics(
    State(state): State<Arc<TransportState>>,
) -> Result<Json<Metrics>, ApiError> {
    state
        .client
        .metrics()
        .await
        .map(Json)
        .map_err(ApiError::operation)
}

async fn files(
    State(state): State<Arc<TransportState>>,
    request: Result<Query<FilesRequest>, QueryRejection>,
) -> Result<Json<Vec<FileSummary>>, ApiError> {
    let Query(request) = request.map_err(ApiError::query)?;
    state
        .client
        .files(request)
        .await
        .map(Json)
        .map_err(ApiError::operation)
}

async fn file_content(
    State(state): State<Arc<TransportState>>,
    request: Result<Query<FileRequest>, QueryRejection>,
) -> Result<Json<FileContent>, ApiError> {
    let Query(request) = request.map_err(ApiError::query)?;
    state
        .client
        .file(request)
        .await
        .map(Json)
        .map_err(ApiError::operation)
}

async fn chunks(
    State(state): State<Arc<TransportState>>,
    request: Result<Query<ChunksRequest>, QueryRejection>,
) -> Result<Json<Vec<ChunkContent>>, ApiError> {
    let Query(request) = request.map_err(ApiError::query)?;
    state
        .client
        .chunks(request)
        .await
        .map(Json)
        .map_err(ApiError::operation)
}

fn allowed_header(
    headers: &HeaderMap,
    name: HeaderName,
    allowed: &[String],
    required: bool,
) -> bool {
    let values = headers.get_all(name);
    let mut values = values.iter();
    let Some(value) = values.next() else {
        return !required;
    };
    if values.next().is_some() {
        return false;
    }
    value.to_str().is_ok_and(|value| {
        allowed
            .iter()
            .any(|allowed| allowed.eq_ignore_ascii_case(value))
    })
}

async fn health(
    State(state): State<Arc<TransportState>>,
) -> Json<ServiceHealth> {
    Json(ServiceHealth {
        instance_id: state.instance_id.clone(),
        status: state.client.health(),
    })
}

async fn search(
    State(state): State<Arc<TransportState>>,
    request: Result<Json<SearchRequest>, JsonRejection>,
) -> Result<Json<Vec<SearchHit>>, ApiError> {
    let Json(request) = request.map_err(ApiError::json)?;
    state
        .client
        .search(request)
        .await
        .map(Json)
        .map_err(ApiError::operation)
}

async fn grep(
    State(state): State<Arc<TransportState>>,
    request: Result<Json<GrepRequest>, JsonRejection>,
) -> Result<Json<GrepOutput>, ApiError> {
    let Json(request) = request.map_err(ApiError::json)?;
    state
        .client
        .grep(request)
        .await
        .map(Json)
        .map_err(ApiError::operation)
}

async fn index(
    State(state): State<Arc<TransportState>>,
    request: Result<Json<IndexRequest>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(request) = request.map_err(ApiError::json)?;
    let summary = state
        .client
        .index(request)
        .await
        .map_err(ApiError::operation)?;
    let status = if summary.failures.is_empty() {
        StatusCode::OK
    } else {
        StatusCode::UNPROCESSABLE_ENTITY
    };
    Ok((status, Json(summary)).into_response())
}

#[derive(Serialize, JsonSchema)]
struct Failure {
    error: String,
}

struct ApiError {
    status: StatusCode,
    failure: Failure,
}

impl ApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            failure: Failure {
                error: message.into(),
            },
        }
    }

    fn json(error: JsonRejection) -> Self {
        let status = match error.status() {
            StatusCode::UNPROCESSABLE_ENTITY => StatusCode::BAD_REQUEST,
            status => status,
        };
        Self::new(status, error.body_text())
    }

    fn query(error: QueryRejection) -> Self {
        Self::new(error.status(), error.body_text())
    }

    fn operation(error: OperationError) -> Self {
        let status = match &error {
            OperationError::Busy
            | OperationError::NotReady
            | OperationError::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
            OperationError::InvalidRequest { .. } => StatusCode::BAD_REQUEST,
            OperationError::NotFound => StatusCode::NOT_FOUND,
            OperationError::Failed { .. } => StatusCode::INTERNAL_SERVER_ERROR,
        };
        Self::new(status, operation_message(&error))
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(self.failure)).into_response()
    }
}

#[derive(Clone)]
struct McpAdapter {
    client: IndexClient,
}

#[derive(Serialize)]
struct SearchOutput {
    hits: Vec<SearchHit>,
}

#[tool_router]
impl McpAdapter {
    #[tool(
        description = "List configured Spaces and their indexed file and chunk counts.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn list_sources(&self) -> Result<CallToolResult, ErrorData> {
        match self.client.read(Indexer::catalog).await {
            Ok(sources) => {
                mcp_result(serde_json::json!({ "sources": sources }), false)
            }
            Err(error) => mcp_error(error),
        }
    }

    #[tool(
        description = "Get total Space, file and chunk counts.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn metrics(&self) -> Result<CallToolResult, ErrorData> {
        match self.client.metrics().await {
            Ok(metrics) => mcp_result(metrics, false),
            Err(error) => mcp_error(error),
        }
    }

    #[tool(
        description = "Browse files in a Space in path order. Limit 1 to 100.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn list_files(
        &self,
        Parameters(request): Parameters<FilesRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        match self.client.files(request).await {
            Ok(files) => {
                mcp_result(serde_json::json!({ "files": files }), false)
            }
            Err(error) => mcp_error(error),
        }
    }

    #[tool(
        description = "Read the indexed text of a file using its search result Space and path.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn get_file_content(
        &self,
        Parameters(request): Parameters<FileRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        match self.client.file(request).await {
            Ok(file) => mcp_result(file, false),
            Err(error) => mcp_error(error),
        }
    }

    #[tool(
        description = "Read ordered chunks from an indexed file. Set offset to the matching ordinal. Limit 1 to 100.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn list_chunks(
        &self,
        Parameters(request): Parameters<ChunksRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        match self.client.chunks(request).await {
            Ok(chunks) => {
                mcp_result(serde_json::json!({ "chunks": chunks }), false)
            }
            Err(error) => mcp_error(error),
        }
    }

    #[tool(
        description = "Search indexed content and return ranked file hits.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn search(
        &self,
        Parameters(request): Parameters<SearchRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        match self.client.search(request).await {
            Ok(hits) => mcp_result(SearchOutput { hits }, false),
            Err(error) => mcp_error(error),
        }
    }

    #[tool(
        description = "Search current source files for text or a regular expression.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn grep(
        &self,
        Parameters(request): Parameters<GrepRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        match self.client.grep(request).await {
            Ok(output) => mcp_result(output, false),
            Err(error) => mcp_error(error),
        }
    }

    #[tool(
        description = "Refresh indexed sources, optionally limited to a Space or relative path.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            open_world_hint = false
        )
    )]
    async fn index(
        &self,
        Parameters(request): Parameters<IndexRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        match self.client.index(request).await {
            Ok(summary) => {
                let failed = !summary.failures.is_empty();
                mcp_result(summary, failed)
            }
            Err(error) => mcp_error(error),
        }
    }
}

impl McpAdapter {
    fn available_tools(&self) -> ToolRouter<Self> {
        let mut tools = Self::tool_router();
        if self.client.snapshot {
            tools.remove_route("index");
            tools.remove_route("grep");
        }
        tools
    }
}

#[tool_handler(router = self.available_tools())]
impl ServerHandler for McpAdapter {
    fn get_info(&self) -> ServerConfig {
        let mut info = ServerConfig::new(
            ServerCapabilities::builder().enable_tools().build(),
        );
        info.server_info =
            Implementation::new(crate::APP_NAME, env!("CARGO_PKG_VERSION"));
        info
    }
}

fn mcp_result<T: Serialize>(
    value: T,
    failed: bool,
) -> Result<CallToolResult, ErrorData> {
    let value = serde_json::to_value(value)
        .map_err(|error| ErrorData::internal_error(error.to_string(), None))?;
    Ok(if failed {
        CallToolResult::structured_error(value)
    } else {
        CallToolResult::structured(value)
    })
}

fn mcp_error(error: OperationError) -> Result<CallToolResult, ErrorData> {
    if let OperationError::InvalidRequest { message } = error {
        return Err(ErrorData::invalid_params(message, None));
    }
    mcp_result(
        Failure {
            error: operation_message(&error),
        },
        true,
    )
}

fn operation_message(error: &OperationError) -> String {
    match error {
        OperationError::Failed { source } => format!("{source:#}"),
        error => error.to_string(),
    }
}
