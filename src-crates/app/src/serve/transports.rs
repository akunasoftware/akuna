//! HTTP and MCP adapters over the same long-lived application operations.

use std::net::SocketAddr;
use std::sync::Arc;

mod live;
mod spec;

use akuna_core::indexing::{
    ChunkContent, DirectoryEntry, FileContent, FileSummary, Index,
    IndexMetrics, MAX_PAGE_SIZE, SearchHit, SourceAccess, SpaceSummary,
};
use axum::extract::{
    ConnectInfo, DefaultBodyLimit, Query, Request, State,
    rejection::{JsonRejection, QueryRejection},
};
use axum::http::{HeaderMap, HeaderName, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Redirect, Response};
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

use crate::serve::listeners::Allowed;
use crate::serve::operations::{
    FileRequest, FilesRequest, GrepOutput, GrepRequest, IndexClient,
    IndexRequest, OperationError, SearchRequest, page_size,
};
use crate::serve::{INSTANCE_HEADER, ServiceHealth};

// Match the SDK's default request budget across both transport adapters.
const MAX_REQUEST_BODY_BYTES: usize = 4 * 1024 * 1024;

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
    allowed: Allowed,
    index_config: &Index,
    shutdown: CancellationToken,
) -> Router {
    let Allowed {
        hosts: authorities,
        origins,
    } = allowed;
    let mcp_client = client.clone();
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(client.rights.is_none())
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
    let mut settings = web_settings(index_config, &state.client);
    settings["instance"] = serde_json::json!(&state.instance_id);
    // A Space name must never terminate the non-executable JSON script element.
    let page = include_str!("web.html").replace(
        "__SETTINGS__",
        &settings.to_string().replace('<', "\\u003c"),
    );
    let routes = if state.client.snapshot {
        Router::new()
    } else {
        Router::new()
            .route("/api/live/directory", get(live::directory))
            .route(
                "/api/live/file",
                get(live::download)
                    .post(live::mutate)
                    .put(live::mutate)
                    .delete(live::mutate),
            )
            .route("/api/live/grep", post(grep))
            .route("/api/index/refresh", post(index))
    };
    // The development reader uses the same presentation hints as the embedded page.
    let routes = if state.client.rights.is_none() {
        routes
            .route("/web/settings.json", get(move || async { Json(settings) }))
    } else {
        routes
    };
    routes
        .route("/", get(|| async { Redirect::temporary("/web") }))
        .route("/web", get(move || web(page)))
        .route("/web/app.js", get(script))
        .route("/web/app.css", get(stylesheet))
        .route("/web/app.svg", get(logo))
        .route(
            "/web/licenses",
            get(|| async { include_str!("web/licenses.md") }),
        )
        .route("/api/openapi.json", get(spec::openapi))
        .route("/api/spaces", get(sources))
        .route("/api/index/metrics", get(metrics))
        .route("/api/index/files", get(files))
        .route("/api/index/directory", get(indexed_directory))
        .route("/api/index/text", get(file_content))
        .route("/api/index/chunks", get(chunks))
        .route("/health", get(health))
        .route("/api/index/search", post(search))
        .nest_service("/mcp", mcp)
        .layer(DefaultBodyLimit::max(MAX_REQUEST_BODY_BYTES))
        .layer(middleware::from_fn_with_state(state.clone(), guard))
        .with_state(state)
}

async fn guard(
    State(state): State<Arc<TransportState>>,
    request: Request,
    next: Next,
) -> Response {
    if state.client.rights.is_none()
        && !request
            .extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .is_some_and(|peer| peer.ip().is_loopback())
    {
        return ApiError::new(
            StatusCode::FORBIDDEN,
            "local service requires a loopback peer",
        )
        .into_response();
    }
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

async fn web(page: String) -> impl IntoResponse {
    (
        [(
            header::CONTENT_SECURITY_POLICY,
            concat!(
                "default-src 'none'; script-src 'self'; style-src 'self'; ",
                "img-src 'self' blob:; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'"
            ),
        )],
        Html(page),
    )
}

async fn script() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        include_str!("web/app.js"),
    )
}

async fn stylesheet() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        include_str!("web/app.css"),
    )
}

async fn logo() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "image/svg+xml")],
        include_str!("web/app.svg"),
    )
}

fn web_settings(index: &Index, client: &IndexClient) -> serde_json::Value {
    let snapshot = client.snapshot;
    // Presentation hints only. Every live operation still checks Space policy.
    let originals = index
        .spaces
        .iter()
        .filter(|space| {
            !snapshot
                && space.source_access != SourceAccess::Disabled
                && client.rights.as_ref().is_none_or(|r| {
                    r.live.contains(&space.name)
                        && r.indexed.contains(&space.name)
                })
        })
        .map(|space| &space.name)
        .collect::<Vec<_>>();
    let mut settings = serde_json::json!({
        "name": crate::APP_NAME,
        "snapshot": snapshot,
        "embeddings": index.embedding_model.resolve().is_some(),
        "originals": originals,
    });
    if let Some(signed_in) =
        client.rights.as_ref().and_then(|rights| rights.signed_in)
    {
        settings["signedIn"] = signed_in.into();
        settings["readerContext"] = serde_json::json!(
            client.rights.as_ref().map(|r| &r.reader_context)
        );
    }
    settings
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ChunksRequest {
    space: String,
    path: String,
    #[serde(default)]
    offset: u32,
    #[serde(default = "page_size")]
    #[schemars(range(min = 1, max = MAX_PAGE_SIZE))]
    limit: u32,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct DirectoryRequest {
    space: String,
    /// Space-relative directory. Omit to list the root.
    #[serde(default)]
    path: String,
}

impl IndexClient {
    async fn indexed_directory(
        &self,
        request: DirectoryRequest,
    ) -> Result<Vec<DirectoryEntry>, OperationError> {
        self.require(|rights| rights.indexed.contains(&request.space))?;
        self.read(move |index| {
            index.indexed_directory(&request.space, &request.path)
        })
        .await
    }

    async fn catalog(&self) -> Result<Vec<SpaceSummary>, OperationError> {
        let health = self.health();
        if health.ready
            && let Some(catalog) = health.catalog
        {
            return Ok(catalog);
        }
        let rights = self.rights.clone();
        self.read(move |index| {
            index.catalog_in(rights.as_ref().map(|r| &r.indexed))
        })
        .await
    }
    async fn metrics(&self) -> Result<IndexMetrics, OperationError> {
        let rights = self.rights.clone();
        self.read(move |index| {
            index.metrics_in(rights.as_ref().map(|r| &r.indexed))
        })
        .await
    }

    async fn files(
        &self,
        request: FilesRequest,
    ) -> Result<Vec<FileSummary>, OperationError> {
        self.require(|rights| rights.indexed.contains(&request.space))?;
        self.read(move |index| {
            index.files(&request.space, request.offset, request.limit)
        })
        .await
    }

    async fn file(
        &self,
        request: FileRequest,
    ) -> Result<FileContent, OperationError> {
        self.require(|rights| rights.indexed.contains(&request.space))?;
        self.read(move |index| index.file(&request.space, &request.path))
            .await?
            .ok_or(OperationError::NotFound)
    }

    async fn chunks(
        &self,
        request: ChunksRequest,
    ) -> Result<Vec<ChunkContent>, OperationError> {
        self.require(|rights| rights.indexed.contains(&request.space))?;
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
}

async fn sources(
    State(state): State<Arc<TransportState>>,
) -> Result<Json<Vec<SpaceSummary>>, ApiError> {
    state
        .client
        .catalog()
        .await
        .map(Json)
        .map_err(ApiError::operation)
}

async fn metrics(
    State(state): State<Arc<TransportState>>,
) -> Result<Json<IndexMetrics>, ApiError> {
    state
        .client
        .metrics()
        .await
        .map(Json)
        .map_err(ApiError::operation)
}

async fn indexed_directory(
    State(state): State<Arc<TransportState>>,
    request: Result<Query<DirectoryRequest>, QueryRejection>,
) -> Result<Json<Vec<DirectoryEntry>>, ApiError> {
    let Query(request) = request.map_err(ApiError::query)?;
    state
        .client
        .indexed_directory(request)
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

pub(super) fn allowed_header(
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
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = request.map_err(ApiError::json)?;
    let (hits, stats) = state
        .client
        .search(request)
        .await
        .map_err(ApiError::operation)?;
    let stats = serde_json::to_string(&stats).map_err(|error| {
        ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
    })?;
    Ok(([("x-search-stats", stats)], Json(hits)))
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
            OperationError::Forbidden => StatusCode::FORBIDDEN,
            OperationError::Conflict => StatusCode::CONFLICT,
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
        description = "Check readiness, indexing progress and source failures.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn get_index_status(&self) -> Result<CallToolResult, ErrorData> {
        mcp_result(self.client.health(), false)
    }

    #[tool(
        description = "List configured Spaces and their indexed file and chunk counts.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn list_spaces(&self) -> Result<CallToolResult, ErrorData> {
        match self.client.catalog().await {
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
    async fn get_index_metrics(&self) -> Result<CallToolResult, ErrorData> {
        match self.client.metrics().await {
            Ok(metrics) => mcp_result(metrics, false),
            Err(error) => mcp_error(error),
        }
    }

    #[tool(
        description = "List immediate children of an indexed directory, including offline snapshots. Omit path for the root.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn list_indexed_directory(
        &self,
        Parameters(request): Parameters<DirectoryRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        match self.client.indexed_directory(request).await {
            Ok(entries) => {
                mcp_result(serde_json::json!({ "entries": entries }), false)
            }
            Err(error) => mcp_error(error),
        }
    }

    #[tool(
        description = "Browse indexed files in a Space in path order. Limit 1 to 100.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn list_indexed_files(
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
    async fn read_indexed_text(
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
    async fn list_indexed_chunks(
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
    async fn search_index(
        &self,
        Parameters(request): Parameters<SearchRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        match self.client.search(request).await {
            Ok((hits, _)) => mcp_result(SearchOutput { hits }, false),
            Err(error) => mcp_error(error),
        }
    }

    #[tool(
        description = "Search current source files for text or a regular expression.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn grep_live_files(
        &self,
        Parameters(request): Parameters<GrepRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        match self.client.grep(request).await {
            Ok(output) => mcp_result(output, false),
            Err(error) => mcp_error(error),
        }
    }

    #[tool(
        description = "Refresh the index from live sources. A relative path requires a Space.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            open_world_hint = false
        )
    )]
    async fn refresh_index(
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
            tools.remove_route("refresh_index");
            tools.remove_route("grep_live_files");
        } else {
            tools += Self::file_tools();
        }
        if let Some(rights) = &self.client.rights {
            tools.remove_route("grep_live_files");
            if rights.indexed.is_empty() {
                for name in [
                    "list_spaces",
                    "get_index_metrics",
                    "list_indexed_files",
                    "list_indexed_directory",
                    "read_indexed_text",
                    "list_indexed_chunks",
                    "search_index",
                ] {
                    tools.remove_route(name);
                }
            }
            if rights.refresh.is_empty() {
                tools.remove_route("refresh_index");
            }
            if rights.live.is_empty() {
                for name in [
                    "list_live_directory",
                    "read_live_text",
                    "download_live_file",
                ] {
                    tools.remove_route(name);
                }
            }
            if rights.write.is_empty() {
                for name in [
                    "create_live_file",
                    "replace_live_file",
                    "delete_live_file",
                ] {
                    tools.remove_route(name);
                }
            }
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
