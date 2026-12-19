//! Opt-in OAuth resource server. Registration, user login and consent belong to the broker.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use akuna_core::config::AppConfig;
use akuna_core::indexing::Index;
use anyhow::{Context, Result, ensure};
use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{HeaderMap, Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use futures_util::{StreamExt, stream};
use oauth2::basic::{
    BasicErrorResponse, BasicRevocationErrorResponse, BasicTokenResponse,
};
use oauth2::{
    AccessToken, Client, ClientId, ClientSecret, EndpointNotSet, EndpointSet,
    IntrospectionUrl, StandardRevocableToken, TokenIntrospectionResponse,
};
use reqwest::{Certificate, Url};
use serde_json::json;
use tokio::time::{Instant, timeout_at};
use tokio_util::sync::CancellationToken;
use tower::ServiceExt;

use crate::APP_NAME;
use crate::serve::access::{Policy, Token};
use crate::serve::browser::Sessions;
use crate::serve::listeners::Allowed;
use crate::serve::operations::IndexClient;
use crate::serve::transports;

type Introspector = Client<
    BasicErrorResponse,
    BasicTokenResponse,
    Token,
    StandardRevocableToken,
    BasicRevocationErrorResponse,
    EndpointNotSet,
    EndpointNotSet,
    EndpointSet,
>;

pub(super) struct Broker {
    policy: Policy,
    oauth: Introspector,
    http: reqwest::Client,
    sessions: Sessions,
}

impl Broker {
    pub(super) fn resource(&self) -> &str {
        &self.policy.resource
    }

    pub(super) fn load(path: &Path, index: &Index) -> Result<Self> {
        ensure!(
            cfg!(any(target_os = "linux", target_vendor = "apple")),
            "shared hosting requires descriptor-relative source access on Linux or Apple platforms"
        );
        let yaml =
            fs::read_to_string(path).context("cannot read shared policy")?;
        let policy: Policy =
            serde_saphyr::from_str(&yaml).context("invalid shared policy")?;
        policy.validate(index)?;
        let mut endpoints = vec![
            &policy.resource,
            &policy.issuer,
            &policy.introspection_endpoint,
        ];
        if let Some(browser) = &policy.browser {
            ensure!(
                !browser.client_id.trim().is_empty(),
                "empty browser client ID"
            );
            endpoints.extend([
                &browser.authorization_endpoint,
                &browser.token_endpoint,
            ]);
        }
        for value in endpoints {
            let url = Url::parse(value)?;
            ensure!(
                url.scheme() == "https"
                    && url.host().is_some()
                    && url.username().is_empty()
                    && url.password().is_none()
                    && url.fragment().is_none()
                    && url.query().is_none(),
                "shared hosting requires explicit HTTPS endpoints"
            );
        }
        ensure!(
            Url::parse(&policy.resource)?.origin().ascii_serialization()
                == policy.resource,
            "resource must be the exact HTTPS origin without trailing slash"
        );
        let key =
            format!("{}_INTROSPECTION_SECRET", APP_NAME.to_ascii_uppercase());
        let secret =
            std::env::var(&key).with_context(|| format!("missing {key}"))?;
        ensure!(
            !secret.is_empty() && !policy.client_id.trim().is_empty(),
            "empty introspection credentials"
        );
        let oauth = Client::new(ClientId::new(policy.client_id.clone()))
            .set_client_secret(ClientSecret::new(secret))
            .set_introspection_url(IntrospectionUrl::new(
                policy.introspection_endpoint.clone(),
            )?);
        let mut http = reqwest::Client::builder()
            .no_proxy()
            .https_only(true)
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(5));
        if let Some(ca) = &policy.introspection_ca {
            http = http
                .add_root_certificate(Certificate::from_pem(&fs::read(ca)?)?);
        }
        Ok(Self {
            policy,
            oauth,
            http: http.build()?,
            sessions: Sessions::default(),
        })
    }

    pub(super) fn exposed(&self) -> Vec<String> {
        self.policy.spaces.keys().cloned().collect()
    }

    fn challenge(&self) -> Response {
        let challenge = format!(
            "Bearer resource_metadata=\"{}/.well-known/oauth-protected-resource\"",
            self.policy.resource
        );
        (
            StatusCode::UNAUTHORIZED,
            [(header::WWW_AUTHENTICATE, challenge)],
            Json(json!({"error":"Authentication required"})),
        )
            .into_response()
    }

    fn bearer(
        &self,
        headers: &HeaderMap,
    ) -> Result<Option<AccessToken>, StatusCode> {
        let mut values = headers.get_all(header::AUTHORIZATION).iter();
        let Some(value) = values.next() else {
            return Ok(None);
        };
        let Some((scheme, bearer)) =
            value.to_str().ok().and_then(|s| s.split_once(' '))
        else {
            return Err(StatusCode::UNAUTHORIZED);
        };
        if values.next().is_some()
            || !scheme.eq_ignore_ascii_case("bearer")
            || bearer.is_empty()
            || !bearer
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-._~+/=".contains(&b))
        {
            return Err(StatusCode::UNAUTHORIZED);
        }
        Ok(Some(AccessToken::new(bearer.to_owned())))
    }

    async fn introspect(
        &self,
        token: &AccessToken,
    ) -> Result<Token, StatusCode> {
        self.oauth
            .introspect(token)
            .request_async(&self.http)
            .await
            .map_err(|_| {
                tracing::warn!("broker introspection failed");
                StatusCode::SERVICE_UNAVAILABLE
            })
    }
}

struct Host {
    broker: Broker,
    client: IndexClient,
    instance: String,
    allowed: Allowed,
    config: Arc<AppConfig>,
    shutdown: CancellationToken,
}

pub(super) fn router(
    broker: Broker,
    client: IndexClient,
    instance: String,
    allowed: Allowed,
    config: Arc<AppConfig>,
    shutdown: CancellationToken,
) -> Router {
    Router::new().fallback(dispatch).with_state(Arc::new(Host {
        broker,
        client,
        instance,
        allowed,
        config,
        shutdown,
    }))
}

fn metadata(policy: &Policy) -> Json<serde_json::Value> {
    Json(json!({
        "resource": policy.resource, "authorization_servers": [&policy.issuer],
        "bearer_methods_supported": ["header"],
        "scopes_supported": ["index:read", "live:read", "live:write", "index:refresh"]
    }))
}

async fn dispatch(State(host): State<Arc<Host>>, request: Request) -> Response {
    let headers = request.headers().clone();
    let reader_page = matches!(request.uri().path(), "/" | "/web");
    let recover_session = reader_page && request.method() == Method::GET;
    let mut response = match authorized(&host, request).await {
        Ok(response) => response,
        Err(StatusCode::UNAUTHORIZED) => {
            let mut challenge = host.broker.challenge();
            if recover_session {
                Sessions::clear_stale_cookie(&headers, &mut challenge);
            }
            if reader_page
                && challenge.headers().contains_key(header::SET_COOKIE)
            {
                challenge.headers_mut().insert(
                    header::CONTENT_TYPE,
                    header::HeaderValue::from_static(
                        "text/html; charset=utf-8",
                    ),
                );
                *challenge.body_mut() = Body::from(
                    "Session expired. <a href='/web'>Reopen reader</a>",
                );
            }
            challenge
        }
        Err(status) => status.into_response(),
    };
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("private, no-store"),
    );
    response.headers_mut().insert(
        header::REFERRER_POLICY,
        header::HeaderValue::from_static("no-referrer"),
    );
    response
}

async fn authorized(
    host: &Host,
    mut request: Request,
) -> Result<Response, StatusCode> {
    let broker = &host.broker;
    let headers = request.headers();
    if !transports::allowed_header(
        headers,
        header::HOST,
        &host.allowed.hosts,
        true,
    ) || !transports::allowed_header(
        headers,
        header::ORIGIN,
        &host.allowed.origins,
        false,
    ) {
        return Err(StatusCode::FORBIDDEN);
    }
    let policy = &broker.policy;
    let path = request.uri().path();
    let get = request.method() == Method::GET;
    let post = request.method() == Method::POST;
    if request.uri().query().is_some_and(|q| {
        Url::parse(&format!("{}?{q}", policy.resource)).is_ok_and(|url| {
            url.query_pairs().any(|(key, _)| key == "access_token")
        })
    }) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let bearer = broker.bearer(headers)?;
    let browser = policy.browser.as_ref();
    if browser.is_some()
        && path == "/auth/logout"
        && post
        && bearer.is_none()
        && headers.contains_key(header::ORIGIN)
    {
        return broker.sessions.logout(headers);
    }
    let session = broker.sessions.reader(headers)?;
    if session.is_some()
        && (bearer.is_some()
            || path.starts_with("/mcp")
            || (!get && !headers.contains_key(header::ORIGIN)))
    {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let callback = browser.is_some() && get && path == "/auth/callback";
    let credentials = if let Some(browser) = browser
        && callback
    {
        if bearer.is_some() || session.is_some() {
            return Err(StatusCode::UNAUTHORIZED);
        }
        Some(
            broker
                .sessions
                .exchange(browser, policy, &broker.http, request.uri(), headers)
                .await?,
        )
    } else {
        bearer.or_else(|| session.as_ref().map(|r| r.token.clone()))
    };
    let token = match &credentials {
        Some(value) => Some(broker.introspect(value).await?),
        None => None,
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    let member = token
        .as_ref()
        .map(|token| {
            broker
                .policy
                .member(token, now.as_secs() as i64)
                .ok_or(StatusCode::UNAUTHORIZED)
        })
        .transpose()?;
    if get
        && matches!(
            path,
            "/.well-known/oauth-protected-resource"
                | "/.well-known/oauth-protected-resource/mcp"
        )
    {
        return Ok(metadata(policy).into_response());
    }
    if let Some(browser) = browser
        && get
        && path == "/auth/login"
        && member.is_none()
    {
        return broker.sessions.login(browser, policy);
    }
    let mut rights = broker.policy.rights(
        &host.config.index,
        member.as_ref(),
        host.client.snapshot,
    );
    if let Some(browser) = browser {
        rights.signed_in = Some(session.is_some());
        rights.reader_context = "anonymous".into();
        if let Some(reader) = &session {
            if rights.indexed != reader.rights.indexed
                || rights.live != reader.rights.live
            {
                return Err(StatusCode::UNAUTHORIZED);
            }
            rights
                .reader_context
                .clone_from(&reader.rights.reader_context);
        }
        if headers
            .get("x-reader-context")
            .is_some_and(|id| id != rights.reader_context.as_str())
        {
            return Err(StatusCode::CONFLICT);
        }
        if session.is_some() || callback {
            if token
                .as_ref()
                .and_then(TokenIntrospectionResponse::client_id)
                .map(|id| id.as_str())
                != Some(browser.client_id.as_str())
            {
                return Err(StatusCode::UNAUTHORIZED);
            }
            rights.write.clear();
            rights.refresh.clear();
        }
        if member.is_none()
            && get
            && path == "/web"
            && rights.indexed.is_empty()
        {
            return Ok(
                axum::response::Redirect::to("/auth/login").into_response()
            );
        }
    }
    if rights.indexed.is_empty()
        && rights.live.is_empty()
        && rights.write.is_empty()
        && rights.refresh.is_empty()
    {
        return Err(if member.is_none() {
            StatusCode::UNAUTHORIZED
        } else {
            StatusCode::FORBIDDEN
        });
    }
    // Stateless MCP prevents a session identifier or event stream crossing identities.
    if request.uri().path().starts_with("/mcp")
        && (request.method() != Method::POST
            || headers.contains_key("mcp-session-id"))
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    let deadline = token
        .as_ref()
        .map(|token| {
            let exp = token.exp().ok_or(StatusCode::UNAUTHORIZED)?.timestamp();
            let remaining = Duration::from_secs(exp as u64)
                .checked_sub(now)
                .ok_or(StatusCode::UNAUTHORIZED)?;
            Instant::now()
                .checked_add(remaining)
                .ok_or(StatusCode::UNAUTHORIZED)
        })
        .transpose()?;
    if callback && let (Some(token), Some(deadline)) = (credentials, deadline) {
        return broker.sessions.start(
            token,
            rights,
            deadline.saturating_duration_since(Instant::now()),
        );
    }
    request.headers_mut().remove(header::COOKIE);
    request.headers_mut().remove(header::AUTHORIZATION);
    let mut client = host.client.clone();
    client.rights = Some(Arc::new(rights));
    let service = transports::router(
        client,
        host.instance.clone(),
        host.allowed.clone(),
        &host.config.index,
        host.shutdown.clone(),
    );
    let response = service.oneshot(request);
    match deadline {
        Some(deadline) => match timeout_at(deadline, response).await {
            Ok(Ok(response)) if Instant::now() < deadline => {
                Ok(expiring(response, deadline))
            }
            _ => Err(StatusCode::UNAUTHORIZED),
        },
        None => Ok(response.await.expect("router is infallible")),
    }
}

pub(super) fn expiring(response: Response, deadline: Instant) -> Response {
    let (parts, body) = response.into_parts();
    let stream = stream::try_unfold(
        body.into_data_stream(),
        move |mut stream| async move {
            if Instant::now() >= deadline {
                return Err(axum::Error::new(std::io::Error::from(
                    std::io::ErrorKind::TimedOut,
                )));
            }
            let next = timeout_at(deadline, stream.next())
                .await
                .map_err(axum::Error::new)?;
            Ok::<_, axum::Error>(next.transpose()?.map(|bytes| (bytes, stream)))
        },
    );
    Response::from_parts(parts, Body::from_stream(stream))
}
