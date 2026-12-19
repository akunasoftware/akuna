//! OpenAPI descriptions derived from the HTTP request and response types.

use std::sync::Arc;

use akuna_core::indexing::{
    ChunkContent, DirectoryEntry, FileContent, FileSummary, IndexMetrics,
    RefreshSummary, SearchHit, SearchStats, SpaceSummary,
};
use axum::Json;
use axum::extract::State;
use schemars::JsonSchema;
use schemars::generate::{Contract, SchemaSettings};
use serde_json::{Value, json};

use crate::serve::ServiceHealth;
use crate::serve::operations::{
    FileRequest, FilesRequest, GrepOutput, GrepRequest, IndexRequest,
    SearchRequest,
};
use crate::serve::transports::live::MutationResult;
use crate::serve::transports::{
    ChunksRequest, DirectoryRequest, Failure, TransportState,
};

/// Describes the JSON API served by this process.
pub(super) async fn openapi(
    State(state): State<Arc<TransportState>>,
) -> Json<Value> {
    let mut index = post::<IndexRequest, RefreshSummary>("Refresh the index");
    index["post"]["responses"]["422"] =
        response::<RefreshSummary>("Refresh completed with file failures");
    let mut file = query::<FileRequest, FileContent>("Read retained text");
    file["get"]["responses"]["404"] = response::<Failure>("File not found");
    let mut document = json!({
        "openapi": "3.1.0",
        "info": {"title": crate::APP_NAME, "version": env!("CARGO_PKG_VERSION")},
        "paths": {
            "/health": get::<ServiceHealth>("Check service readiness"),
            "/api/index/search": post::<SearchRequest, Vec<SearchHit>>("Search retained content"),
            "/api/live/grep": post::<GrepRequest, GrepOutput>("Search live source files"),
            "/api/index/refresh": index,
            "/api/spaces": get::<Vec<SpaceSummary>>("List configured Spaces"),
            "/api/index/metrics": get::<IndexMetrics>("Count indexed content"),
            "/api/index/directory": query::<DirectoryRequest, Vec<DirectoryEntry>>("List an indexed directory"),
            "/api/index/files": query::<FilesRequest, Vec<FileSummary>>("List indexed files"),
            "/api/index/text": file,
            "/api/index/chunks": query::<ChunksRequest, Vec<ChunkContent>>("List file chunks")
        }
    });
    document["paths"]["/api/index/search"]["post"]["responses"]["200"]["headers"] = json!({
        "X-Search-Stats": {
            "description": "Core search measurements for this response",
            "content": { "application/json": { "schema": schema::<SearchStats>(Contract::Serialize) } }
        }
    });
    if state.client.snapshot
        && let Some(paths) = document["paths"].as_object_mut()
    {
        paths.remove("/api/index/refresh");
        paths.remove("/api/live/grep");
    } else if !state.client.snapshot {
        document["paths"]["/api/live/directory"] =
            query::<DirectoryRequest, Vec<DirectoryEntry>>(
                "List a live directory",
            );
        document["paths"]["/api/live/file"] = live_file();
    }
    if state.client.rights.is_some()
        && let Some(paths) = document["paths"].as_object_mut()
    {
        paths.remove("/api/live/grep");
    }
    Json(document)
}

fn live_file() -> Value {
    let mut file = query::<FileRequest, Failure>("Download original bytes");
    let binary = json!({"application/octet-stream": {"schema": {"type": "string", "format": "binary"}}});
    file["get"]["responses"]["200"] =
        json!({"description": "Original file", "content": binary});
    for (method, summary, status) in [
        ("post", "Create without replacing", "201"),
        ("put", "Replace an existing file", "200"),
        ("delete", "Delete a regular file", "200"),
    ] {
        file[method] = json!({
            "summary": summary,
            "parameters": file["get"]["parameters"],
            "responses": {
                (status): response::<MutationResult>("File changed and index refreshed"),
                "422": response::<MutationResult>("Change applied with follow-up failures"),
                "default": response::<Failure>("Request failed")
            }
        });
        if method != "delete" {
            file[method]["requestBody"] =
                json!({"required": true, "content": binary});
        }
    }
    file
}

fn schema<T: JsonSchema>(contract: Contract) -> Value {
    SchemaSettings::draft2020_12()
        .with(|settings| {
            settings.contract = contract;
            settings.meta_schema = None;
            settings.inline_subschemas = true;
        })
        .into_generator()
        .into_root_schema_for::<T>()
        .to_value()
}

fn response<T: JsonSchema>(description: &str) -> Value {
    json!({
        "description": description,
        "content": {"application/json": {"schema": schema::<T>(Contract::Serialize)}}
    })
}

fn responses<T: JsonSchema>() -> Value {
    json!({
        "200": response::<T>("Success"),
        "default": response::<Failure>("Request failed")
    })
}

fn get<T: JsonSchema>(summary: &str) -> Value {
    json!({"get": {"summary": summary, "responses": responses::<T>()}})
}

fn query<Q: JsonSchema, T: JsonSchema>(summary: &str) -> Value {
    let request = schema::<Q>(Contract::Deserialize);
    let required = request["required"].as_array();
    let parameters = request["properties"].as_object().into_iter().flatten()
        .map(|(name, property)| json!({
            "name": name,
            "in": "query",
            "required": required.is_some_and(|fields| fields.iter().any(|field| field == name.as_str())),
            "schema": property
        }))
        .collect::<Vec<_>>();
    let mut path = get::<T>(summary);
    path["get"]["parameters"] = Value::Array(parameters);
    path
}

fn post<Q: JsonSchema, T: JsonSchema>(summary: &str) -> Value {
    json!({"post": {
        "summary": summary,
        "requestBody": {
            "required": true,
            "content": {"application/json": {"schema": schema::<Q>(Contract::Deserialize)}}
        },
        "responses": responses::<T>()
    }})
}
