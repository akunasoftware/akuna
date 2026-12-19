//! Optional read-only browser client. Tokens and PKCE verifiers stay server-side.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode, Uri, header};
use axum::response::{IntoResponse, Redirect, Response};
use oauth2::basic::BasicClient;
use oauth2::{
    AccessToken, AuthUrl, AuthorizationCode, ClientId, CsrfToken, EndpointSet,
    PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, Scope, TokenResponse,
    TokenUrl,
};
use serde::Deserialize;

use crate::serve::access::{Policy, Rights};

const STATE: &str = "__Host-login";
const SESSION: &str = "__Host-reader";
const LIMIT: usize = 1024;
const LIFETIME: Duration = Duration::from_secs(300);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Browser {
    pub(super) authorization_endpoint: String,
    pub(super) token_endpoint: String,
    pub(super) client_id: String,
}

#[derive(Deserialize)]
struct Callback {
    state: String,
    code: String,
    iss: Option<String>,
}

type OAuth = BasicClient<
    EndpointSet,
    oauth2::EndpointNotSet,
    oauth2::EndpointNotSet,
    oauth2::EndpointNotSet,
    EndpointSet,
>;

#[derive(Clone)]
pub(super) struct Reader {
    pub(super) token: AccessToken,
    pub(super) rights: Rights,
    until: Instant,
}

#[derive(Default)]
pub(super) struct Sessions {
    pending: Mutex<HashMap<String, (Instant, PkceCodeVerifier)>>,
    readers: Mutex<HashMap<String, Reader>>,
}

fn cookie<'a>(
    headers: &'a HeaderMap,
    name: &str,
) -> Result<Option<&'a str>, StatusCode> {
    let mut found = None;
    for header in headers.get_all(header::COOKIE) {
        for pair in header
            .to_str()
            .map_err(|_| StatusCode::UNAUTHORIZED)?
            .split(';')
        {
            let (key, value) =
                pair.trim().split_once('=').unwrap_or((pair.trim(), ""));
            if key == name
                && (value.is_empty() || found.replace(value).is_some())
            {
                return Err(StatusCode::UNAUTHORIZED);
            }
        }
    }
    Ok(found)
}

fn redirect(url: &str, name: &str, value: &str, seconds: u64) -> Response {
    let cookie = format!(
        "{name}={value}; Max-Age={seconds}; Path=/; Secure; HttpOnly; SameSite=Lax"
    );
    ([(header::SET_COOKIE, cookie)], Redirect::to(url)).into_response()
}

impl Browser {
    fn client(&self, policy: &Policy) -> OAuth {
        BasicClient::new(ClientId::new(self.client_id.clone()))
            .set_auth_uri(
                AuthUrl::new(self.authorization_endpoint.clone())
                    .expect("validated authorization endpoint"),
            )
            .set_token_uri(
                TokenUrl::new(self.token_endpoint.clone())
                    .expect("validated token endpoint"),
            )
            .set_redirect_uri(
                RedirectUrl::new(format!("{}/auth/callback", policy.resource))
                    .expect("validated origin"),
            )
    }
}

impl Sessions {
    pub(super) fn login(
        &self,
        browser: &Browser,
        policy: &Policy,
    ) -> Result<Response, StatusCode> {
        let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
        let (url, state) = browser
            .client(policy)
            .authorize_url(CsrfToken::new_random)
            .set_pkce_challenge(challenge)
            .add_scope(Scope::new("index:read".into()))
            .add_scope(Scope::new("live:read".into()))
            .add_extra_param("resource", &policy.resource)
            .url();
        let mut pending = self.pending.lock().expect("login lock poisoned");
        pending.retain(|_, (until, _)| *until > Instant::now());
        if pending.len() >= LIMIT {
            return Err(StatusCode::TOO_MANY_REQUESTS);
        }
        pending.insert(
            state.secret().clone(),
            (Instant::now() + LIFETIME, verifier),
        );
        Ok(redirect(
            url.as_str(),
            STATE,
            state.secret(),
            LIFETIME.as_secs(),
        ))
    }

    pub(super) async fn exchange(
        &self,
        browser: &Browser,
        policy: &Policy,
        http: &reqwest::Client,
        uri: &Uri,
        headers: &HeaderMap,
    ) -> Result<AccessToken, StatusCode> {
        let Query(query) = Query::<Callback>::try_from_uri(uri)
            .map_err(|_| StatusCode::BAD_REQUEST)?;
        if cookie(headers, STATE)? != Some(&query.state)
            || query.iss.as_ref().is_some_and(|iss| iss != &policy.issuer)
        {
            return Err(StatusCode::UNAUTHORIZED);
        }
        let (_, verifier) = self
            .pending
            .lock()
            .expect("login lock poisoned")
            .remove(&query.state)
            .filter(|(until, _)| *until > Instant::now())
            .ok_or(StatusCode::UNAUTHORIZED)?;
        let token = browser
            .client(policy)
            .exchange_code(AuthorizationCode::new(query.code))
            .set_pkce_verifier(verifier)
            .add_extra_param("resource", &policy.resource)
            .request_async(http)
            .await
            .map_err(|_| StatusCode::UNAUTHORIZED)?;
        Ok(token.access_token().clone())
    }

    pub(super) fn start(
        &self,
        token: AccessToken,
        mut rights: Rights,
        lifetime: Duration,
    ) -> Result<Response, StatusCode> {
        let mut readers = self.readers.lock().expect("reader lock poisoned");
        readers.retain(|_, reader| reader.until > Instant::now());
        if readers.len() >= LIMIT {
            return Err(StatusCode::TOO_MANY_REQUESTS);
        }
        let session = CsrfToken::new_random();
        let lifetime = lifetime.min(Duration::from_secs(3600));
        // This independent page marker is never accepted as a credential.
        rights.reader_context = CsrfToken::new_random().secret().clone();
        readers.insert(
            session.secret().clone(),
            Reader {
                token,
                rights,
                until: Instant::now() + lifetime,
            },
        );
        Ok(redirect(
            "/web",
            SESSION,
            session.secret(),
            lifetime.as_secs(),
        ))
    }

    pub(super) fn reader(
        &self,
        headers: &HeaderMap,
    ) -> Result<Option<Reader>, StatusCode> {
        let Some(key) = cookie(headers, SESSION)? else {
            return Ok(None);
        };
        let readers = self.readers.lock().expect("reader lock poisoned");
        let reader = readers
            .get(key)
            .filter(|reader| reader.until > Instant::now())
            .ok_or(StatusCode::UNAUTHORIZED)?;
        Ok(Some(reader.clone()))
    }

    pub(super) fn clear_stale_cookie(
        headers: &HeaderMap,
        response: &mut Response,
    ) {
        if cookie(headers, SESSION).ok().flatten().is_some()
            && !headers.contains_key(header::AUTHORIZATION)
        {
            response.headers_mut().insert(header::SET_COOKIE, header::HeaderValue::from_static("__Host-reader=; Max-Age=0; Path=/; Secure; HttpOnly; SameSite=Lax"));
        }
    }

    pub(super) fn logout(
        &self,
        headers: &HeaderMap,
    ) -> Result<Response, StatusCode> {
        let key = cookie(headers, SESSION)?.ok_or(StatusCode::UNAUTHORIZED)?;
        let mut readers = self.readers.lock().expect("reader lock poisoned");
        let reader = readers.get(key).ok_or(StatusCode::UNAUTHORIZED)?;
        if !headers.get("x-reader-context").is_some_and(|context| {
            context == reader.rights.reader_context.as_str()
        }) {
            return Err(StatusCode::CONFLICT);
        }
        readers.remove(key);
        Ok(redirect("/web", SESSION, "", 0))
    }
}
