//! OpenAPI descriptions derived from the HTTP request and response types.

use std::sync::Arc;

use akuna_core::indexing::{
    ChunkContent, FileContent, FileSummary, RefreshSummary, SearchHit,
    SpaceSummary,
};
use axum::Json;
use axum::extract::State;
use schemars::JsonSchema;
use schemars::generate::{Contract, SchemaSettings};
use serde_json::{Value, json};

use crate::serve::ServiceHealth;
use crate::serve::operations::{
    GrepOutput, GrepRequest, IndexRequest, SearchRequest,
};
use crate::serve::transports::{
    ChunksRequest, Failure, FileRequest, FilesRequest, Metrics, TransportState,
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
            "/api/search": post::<SearchRequest, Vec<SearchHit>>("Search retained content"),
            "/api/grep": post::<GrepRequest, GrepOutput>("Search live source files"),
            "/api/index": index,
            "/api/knowledge/sources": get::<Vec<SpaceSummary>>("List configured Spaces"),
            "/api/knowledge/metrics": get::<Metrics>("Count indexed content"),
            "/api/knowledge/files": query::<FilesRequest, Vec<FileSummary>>("List indexed files"),
            "/api/knowledge/files/content": file,
            "/api/knowledge/chunks": query::<ChunksRequest, Vec<ChunkContent>>("List file chunks")
        }
    });
    if state.client.snapshot
        && let Some(paths) = document["paths"].as_object_mut()
    {
        paths.remove("/api/index");
        paths.remove("/api/grep");
    }
    Json(document)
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
