//! Live source adapters. Snapshots register neither routes nor tools.

use akuna_core::indexing::Original;
use std::io::Cursor;
use std::sync::Arc;
use tokio_util::either::Either;

use akuna_core::indexing::{DirectoryEntry, FileMutation, RefreshSummary};
use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::{
    Query, State,
    rejection::{BytesRejection, QueryRejection},
};
use axum::http::{HeaderMap, Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use base64::{Engine, engine::general_purpose::STANDARD};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{ErrorData, tool, tool_router};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncSeekExt, SeekFrom};
use tokio_util::io::ReaderStream;

use crate::serve::operations::{FileRequest, IndexClient, OperationError};
use crate::serve::transports::{
    ApiError, DirectoryRequest, McpAdapter, TransportState, mcp_error,
    mcp_result,
};

#[derive(Serialize, JsonSchema)]
pub(super) struct MutationResult {
    applied: bool,
    refresh: RefreshSummary,
}

impl IndexClient {
    async fn directory(
        &self,
        request: DirectoryRequest,
    ) -> Result<Vec<DirectoryEntry>, OperationError> {
        self.require(|rights| rights.live.contains(&request.space))?;
        self.read_source(move |index| {
            index.list_directory(&request.space, &request.path)
        })
        .await
    }

    async fn original(
        &self,
        request: FileRequest,
    ) -> Result<Either<tokio::fs::File, Cursor<Vec<u8>>>, OperationError> {
        self.require(|rights| rights.live.contains(&request.space))?;
        self.read_source(move |index| {
            index.open_source(&request.space, &request.path)
        })
        .await?
        .map(|source| match source {
            Original::File(file) => {
                Either::Left(tokio::fs::File::from_std(file))
            }
            Original::Member(bytes) => Either::Right(Cursor::new(bytes)),
        })
        .ok_or(OperationError::NotFound)
    }
}

pub(super) async fn directory(
    State(state): State<Arc<TransportState>>,
    request: Result<Query<DirectoryRequest>, QueryRejection>,
) -> Result<Json<Vec<DirectoryEntry>>, ApiError> {
    let Query(request) = request.map_err(ApiError::query)?;
    state
        .client
        .directory(request)
        .await
        .map(Json)
        .map_err(ApiError::operation)
}

pub(super) async fn download(
    State(state): State<Arc<TransportState>>,
    request: Result<Query<FileRequest>, QueryRejection>,
) -> Result<Response, ApiError> {
    let Query(request) = request.map_err(ApiError::query)?;
    let file = state
        .client
        .original(request)
        .await
        .map_err(ApiError::operation)?;
    let body = Body::from_stream(ReaderStream::new(file));
    Ok((
        [
            (header::CONTENT_TYPE, "application/octet-stream"),
            (header::CONTENT_DISPOSITION, "attachment"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        body,
    )
        .into_response())
}

pub(super) async fn mutate(
    State(state): State<Arc<TransportState>>,
    method: Method,
    headers: HeaderMap,
    request: Result<Query<FileRequest>, QueryRejection>,
    body: Result<Bytes, BytesRejection>,
) -> Result<Response, ApiError> {
    let Query(request) = request.map_err(ApiError::query)?;
    let body =
        body.map_err(|error| ApiError::new(error.status(), error.body_text()))?;
    let change = if method == Method::DELETE {
        if !body.is_empty() {
            return Err(ApiError::new(
                StatusCode::BAD_REQUEST,
                "DELETE takes no body",
            ));
        }
        FileMutation::Delete
    } else {
        if headers
            .get(header::CONTENT_TYPE)
            .is_none_or(|value| value != "application/octet-stream")
        {
            return Err(ApiError::new(
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "expected application/octet-stream",
            ));
        }
        if method == Method::POST {
            FileMutation::Create(body.to_vec())
        } else {
            FileMutation::Update(body.to_vec())
        }
    };
    let refresh = state
        .client
        .mutate(request, change)
        .await
        .map_err(ApiError::operation)?;
    let status = if !refresh.failures.is_empty() {
        StatusCode::UNPROCESSABLE_ENTITY
    } else if method == Method::POST {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((
        status,
        Json(MutationResult {
            applied: true,
            refresh,
        }),
    )
        .into_response())
}

// Leave room for JSON escaping and both MCP text and structured output.
const DOWNLOAD_CHUNK: usize = 1024 * 1024;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DownloadRequest {
    space: String,
    path: String,
    /// Byte offset returned as next_offset by the preceding download.
    #[serde(default)]
    offset: u64,
}

#[derive(Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum Encoding {
    #[default]
    Utf8,
    Base64,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct WriteRequest {
    space: String,
    path: String,
    content: String,
    #[serde(default)]
    encoding: Encoding,
}

impl WriteRequest {
    fn decode(self) -> Result<(FileRequest, Vec<u8>), ErrorData> {
        let bytes = match self.encoding {
            Encoding::Utf8 => self.content.into_bytes(),
            Encoding::Base64 => {
                STANDARD.decode(self.content).map_err(|error| {
                    ErrorData::invalid_params(error.to_string(), None)
                })?
            }
        };
        Ok((
            FileRequest {
                space: self.space,
                path: self.path,
            },
            bytes,
        ))
    }
}

impl McpAdapter {
    async fn change(
        &self,
        request: FileRequest,
        change: FileMutation,
    ) -> Result<CallToolResult, ErrorData> {
        match self.client.mutate(request, change).await {
            Ok(refresh) => {
                let failed = !refresh.failures.is_empty();
                mcp_result(
                    MutationResult {
                        applied: true,
                        refresh,
                    },
                    failed,
                )
            }
            Err(error) => mcp_error(error),
        }
    }

    async fn read_original(
        &self,
        request: FileRequest,
        offset: Option<u64>,
    ) -> Result<CallToolResult, ErrorData> {
        let file = match self.client.original(request).await {
            Ok(file) => file,
            Err(error) => return mcp_error(error),
        };
        let mut file = file;
        if let Some(start) = offset
            && let Err(error) = file.seek(SeekFrom::Start(start)).await
        {
            return mcp_error(OperationError::Failed {
                source: error.into(),
            });
        }
        let mut bytes = Vec::new();
        if let Err(error) = file
            .take(DOWNLOAD_CHUNK as u64 + 1)
            .read_to_end(&mut bytes)
            .await
        {
            return mcp_error(OperationError::Failed {
                source: error.into(),
            });
        }
        if let Some(start) = offset {
            let next = (bytes.len() > DOWNLOAD_CHUNK)
                .then(|| start + DOWNLOAD_CHUNK as u64);
            bytes.truncate(DOWNLOAD_CHUNK);
            mcp_result(
                json!({"content_base64": STANDARD.encode(bytes), "next_offset": next}),
                false,
            )
        } else if bytes.len() > DOWNLOAD_CHUNK {
            mcp_result(
                json!({"error": "file exceeds 1 MiB, use download_live_file"}),
                true,
            )
        } else {
            match String::from_utf8(bytes) {
                Ok(text) => mcp_result(json!({"text": text}), false),
                Err(_) => mcp_result(
                    json!({"error": "not UTF-8, use download_live_file"}),
                    true,
                ),
            }
        }
    }
}

#[tool_router(router = file_tools, vis = "pub(super)")]
impl McpAdapter {
    #[tool(
        description = "List immediate live files and directories. Omit path for the Space root.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn list_live_directory(
        &self,
        Parameters(request): Parameters<DirectoryRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        match self.client.directory(request).await {
            Ok(entries) => mcp_result(json!({"entries": entries}), false),
            Err(error) => mcp_error(error),
        }
    }

    #[tool(
        description = "Read a live UTF-8 original. For indexed text use read_indexed_text.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn read_live_text(
        &self,
        Parameters(request): Parameters<FileRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        self.read_original(request, None).await
    }

    #[tool(
        description = "Download original bytes, up to 1 MiB as content_base64. Repeat with offset = next_offset until null.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn download_live_file(
        &self,
        Parameters(request): Parameters<DownloadRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        self.read_original(
            FileRequest {
                space: request.space,
                path: request.path,
            },
            Some(request.offset),
        )
        .await
    }

    #[tool(
        description = "Create a new file without overwriting. Supply utf8 (default) or base64 content. On error with applied=true, retry only refresh_index.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            open_world_hint = false
        )
    )]
    async fn create_live_file(
        &self,
        Parameters(request): Parameters<WriteRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        let (file, bytes) = request.decode()?;
        self.change(file, FileMutation::Create(bytes)).await
    }

    #[tool(
        description = "Replace an existing file with utf8 (default) or base64 content. On error with applied=true, retry only refresh_index.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            open_world_hint = false
        )
    )]
    async fn replace_live_file(
        &self,
        Parameters(request): Parameters<WriteRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        let (file, bytes) = request.decode()?;
        self.change(file, FileMutation::Update(bytes)).await
    }

    #[tool(
        description = "Delete an existing source file and refresh its index entry. On error with applied=true, retry only refresh_index.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            open_world_hint = false
        )
    )]
    async fn delete_live_file(
        &self,
        Parameters(request): Parameters<FileRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        self.change(request, FileMutation::Delete).await
    }
}
