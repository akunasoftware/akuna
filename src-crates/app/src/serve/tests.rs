use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use akuna_core::config::{AppConfig, ServerConfig};
use akuna_core::indexing::Space;
use anyhow::Result;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::StreamExt;
use serde_json::json;
use tempfile::tempdir;
use tokio::net::TcpListener;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use tower::ServiceExt;

use crate::serve::listeners::Listeners;
use crate::serve::operations::{IndexRequest, IndexRuntime};
use crate::serve::{CommandTarget, DESCRIPTOR_VERSION, Endpoint, Registration};

#[tokio::test(start_paused = true)]
async fn expired_download_cannot_release_buffered_bytes() {
    let chunks = futures_util::stream::iter([
        Ok::<_, std::io::Error>("first"),
        Ok("private"),
    ]);
    let response = Response::new(Body::from_stream(chunks));
    let ttl = Duration::from_secs(10);
    let mut body =
        crate::serve::shared::expiring(response, Instant::now() + ttl)
            .into_body()
            .into_data_stream();
    assert!(matches!(body.next().await, Some(Ok(bytes)) if bytes == "first"));
    tokio::time::advance(ttl).await;
    assert!(matches!(body.next().await, Some(Err(_))));
}

#[tokio::test]
async fn wait_for_ready_and_retry_only_reads() -> Result<()> {
    let root = tempdir()?;
    let mut config = AppConfig::default();
    config.index.data_dir = Some(root.path().canonicalize()?);
    let config = Arc::new(config);
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let endpoint = Endpoint {
        index: serde_json::to_value(&config.index)?,
        version: DESCRIPTOR_VERSION,
        url: format!("http://{}", listener.local_addr()?),
        instance_id: "fixture".into(),
    };
    let registration = Registration::publish(root.path(), &endpoint)?;
    let probes = Arc::new(AtomicUsize::new(0));
    let checks = Arc::clone(&probes);
    let reads = Arc::new(AtomicUsize::new(0));
    let catalogs = Arc::clone(&reads);
    let readiness = Arc::clone(&probes);
    let refreshes = Arc::new(AtomicUsize::new(0));
    let writes = Arc::clone(&refreshes);
    let router = Router::new()
        .route("/health", get(move || {
            let ready = checks.fetch_add(1, Ordering::Relaxed) > 0;
            async move {
                Json(json!({"instance_id": "fixture", "ready": ready, "degraded": false}))
            }
        }))
        .route("/api/spaces", get(move || {
            let ready = readiness.load(Ordering::Relaxed) >= 2;
            let attempt = catalogs.fetch_add(1, Ordering::Relaxed);
            async move {
                if !ready {
                    return Err(StatusCode::BAD_REQUEST);
                }
                if attempt != 1 {
                    return Err(StatusCode::SERVICE_UNAVAILABLE);
                }
                Ok(Json(json!([{"name": "recovered", "files": 7, "chunks": 11}])))
            }
        }))
        .route("/api/index/refresh", post(move || {
            writes.fetch_add(1, Ordering::Relaxed);
            async { StatusCode::SERVICE_UNAVAILABLE }
        }));
    let requests = async {
        let recovered =
            CommandTarget::read(Arc::clone(&config), CommandTarget::catalog)
                .await?;
        assert_eq!(recovered.len(), 1);
        let space = &recovered[0];
        assert_eq!(
            (space.name.as_str(), space.files, space.chunks),
            ("recovered", 7, 11)
        );
        assert_eq!(reads.load(Ordering::Relaxed), 2);
        assert_eq!(probes.load(Ordering::Relaxed), 3);
        let exhausted =
            CommandTarget::read(Arc::clone(&config), CommandTarget::catalog)
                .await;
        assert!(
            exhausted.is_err_and(|error| error.to_string().contains("503"))
        );
        assert_eq!(reads.load(Ordering::Relaxed), 4);
        let refresh =
            CommandTarget::index(config, IndexRequest::default()).await;
        assert!(refresh.is_err_and(|error| error.to_string().contains("503")));
        assert_eq!(refreshes.load(Ordering::Relaxed), 1);
        Ok::<_, anyhow::Error>(())
    };
    tokio::select! {
        result = axum::serve(listener, router) => anyhow::bail!("fixture stopped: {result:?}"),
        result = tokio::time::timeout(Duration::from_secs(5), requests) => result??,
    }
    let mut successor = endpoint.clone();
    successor.instance_id = "next".into();
    let next = Registration::publish(root.path(), &successor)?;
    drop(registration);
    let descriptor = root.path().join(crate::serve::DESCRIPTOR_FILENAME);
    assert!(
        crate::serve::read_endpoint(&descriptor)?
            .is_some_and(|e| e.instance_id == "next")
    );
    drop(next);
    assert!(!descriptor.exists());
    Ok(())
}

#[tokio::test]
async fn wildcard_keeps_local_privileges_on_loopback() -> Result<()> {
    let root = tempdir()?;
    let mut config = AppConfig::default();
    config.index.data_dir = Some(root.path().canonicalize()?);
    let source = tempdir()?;
    config.index.spaces.push(Space {
        name: "notes".into(),
        path: source.path().canonicalize()?,
        ..Space::default()
    });
    config.server.interfaces = Some(vec!["0.0.0.0".into()]);
    config.server.port = 0;
    let bindings = Listeners::open(&config.server, None, None).await?;
    let local = bindings.local.expect("wildcard includes loopback");
    assert!(local.ip().is_loopback());
    assert_ne!(local.port(), 0);
    let config = Arc::new(config);
    let runtime = IndexRuntime::start(config.clone(), false, None, vec![])?;
    let router = crate::serve::transports::router(
        runtime.client(),
        "test".into(),
        bindings.allowed,
        &config.index,
        CancellationToken::new(),
    );
    for (peer, expected) in [
        (Some(local), StatusCode::OK),
        (
            Some("192.0.2.10:48000".parse::<SocketAddr>()?),
            StatusCode::FORBIDDEN,
        ),
        (None, StatusCode::FORBIDDEN),
    ] {
        let mut request = Request::get("/health")
            .header("Host", local.to_string())
            .header("X-Forwarded-For", "127.0.0.1")
            .header("Forwarded", "for=127.0.0.1")
            .body(Body::empty())?;
        if let Some(peer) = peer {
            request.extensions_mut().insert(ConnectInfo(peer));
        }
        let response = router.clone().oneshot(request).await?;
        assert_eq!(response.status(), expected, "peer {peer:?}");
    }
    runtime.shutdown().await
}

#[tokio::test]
async fn bind_and_release_all_interfaces_together() -> Result<()> {
    let mut config = ServerConfig {
        interfaces: Some(vec!["127.0.0.1".into(), "::1".into()]),
        port: 0,
        ..Default::default()
    };
    let bindings = Listeners::open(&config, None, None).await?;
    let addresses = bindings
        .sockets
        .iter()
        .map(TcpListener::local_addr)
        .collect::<std::io::Result<Vec<_>>>()?;
    assert_eq!(addresses.len(), 2);
    config.port = addresses[0].port();
    assert_ne!(config.port, 0);
    assert_eq!(addresses[1].port(), config.port);
    let stop = CancellationToken::new();
    let server = crate::serve::listeners::serve(
        bindings.sockets,
        Router::new().route("/", get(|| async { "reader" })),
        stop.clone(),
    );
    let client = reqwest::Client::builder().no_proxy().build()?;
    let requests = async {
        for address in &addresses {
            let response =
                client.get(format!("http://{address}/")).send().await?;
            assert_eq!(response.text().await?, "reader");
        }
        stop.cancel();
        Ok::<_, anyhow::Error>(())
    };
    tokio::time::timeout(Duration::from_secs(10), async {
        tokio::try_join!(server, requests)
    })
    .await??;

    let mut rebound = Listeners::open(&config, None, None).await?;
    let occupied = rebound.sockets.remove(1);
    drop(rebound);
    let failure = Listeners::open(&config, None, None)
        .await
        .err()
        .expect("second listener is busy");
    assert!(
        failure
            .to_string()
            .contains(&occupied.local_addr()?.to_string()),
        "{failure:#}"
    );
    let first = Listeners::open(&config, Some(addresses[0]), None).await?;
    assert_eq!(first.local, Some(addresses[0]));
    Ok(())
}
