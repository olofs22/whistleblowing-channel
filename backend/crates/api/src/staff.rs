use crate::problem::Problem;
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State, rejection::JsonRejection},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::post,
};
use infrastructure::passkeys::{AuthError, CHALLENGE_SECONDS, Passkeys, SESSION_SECONDS};
use serde::Deserialize;
use serde_json::Value;
use std::sync::Arc;
use utoipa::ToSchema;

const CHALLENGE: &str = "__Host-staff-challenge";
const SESSION: &str = "__Host-staff-session";

pub fn routes(auth: Passkeys) -> Router {
    Router::new()
        .route("/api/staff/start", post(start))
        .route("/api/staff/finish", post(finish))
        .route("/api/staff/session", post(session))
        .route("/api/staff/logout", post(logout))
        .layer(DefaultBodyLimit::max(65536))
        .with_state(Arc::new(auth))
}

#[derive(Deserialize, ToSchema)]
pub struct Start {
    account: String,
    invitation: Option<String>,
}

impl From<AuthError> for Problem {
    fn from(error: AuthError) -> Self {
        match error {
            AuthError::Denied => Problem::new(
                StatusCode::UNAUTHORIZED,
                "authentication_failed",
                "Authentication failed",
            ),
            AuthError::Unavailable => Problem::service_unavailable(),
        }
    }
}

fn same_origin(auth: &Passkeys, headers: &HeaderMap) -> Result<(), AuthError> {
    if headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) == Some(auth.origin()) {
        Ok(())
    } else {
        Err(AuthError::Denied)
    }
}

fn cookie<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|h| h.to_str().ok())
        .flat_map(|h| h.split(';'))
        .filter_map(|p| p.trim().split_once('='))
        .find_map(|(k, v)| (k == name).then_some(v))
}

fn set_cookie(
    response: &mut Response,
    name: &str,
    value: &str,
    seconds: u64,
) -> Result<(), Problem> {
    let mut header = HeaderValue::from_str(&format!(
        "{name}={value}; Path=/; Max-Age={seconds}; Secure; HttpOnly; SameSite=Strict"
    ))
    .map_err(|_| Problem::service_unavailable())?;
    header.set_sensitive(true);
    response.headers_mut().append(header::SET_COOKIE, header);
    Ok(())
}

#[utoipa::path(post, path="/api/staff/start", tag="staff", request_body=Start,
    responses((status=200, description="WebAuthn creation or request options", body=Object),
              (status=401, body=Problem), (status=503, body=Problem)))]
pub async fn start(
    State(auth): State<Arc<Passkeys>>,
    headers: HeaderMap,
    body: Result<Json<Start>, JsonRejection>,
) -> Result<Response, Problem> {
    same_origin(&auth, &headers)?;
    let Json(input) = body?;
    let (options, token) = auth
        .start(&input.account, input.invitation.as_deref())
        .await?;
    let mut response = Json(options).into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    set_cookie(&mut response, CHALLENGE, &token, CHALLENGE_SECONDS)?;
    Ok(response)
}

#[utoipa::path(post, path="/api/staff/finish", tag="staff", request_body=Object,
    responses((status=204, description="Session created"), (status=401, body=Problem), (status=503, body=Problem)))]
pub async fn finish(
    State(auth): State<Arc<Passkeys>>,
    headers: HeaderMap,
    body: Result<Json<Value>, JsonRejection>,
) -> Result<Response, Problem> {
    same_origin(&auth, &headers)?;
    let challenge = cookie(&headers, CHALLENGE).ok_or(AuthError::Denied)?;
    let token = auth.finish(challenge, body?.0).await?;
    let mut response = StatusCode::NO_CONTENT.into_response();
    set_cookie(&mut response, CHALLENGE, "", 0)?;
    set_cookie(&mut response, SESSION, &token, SESSION_SECONDS as u64)?;
    Ok(response)
}

#[utoipa::path(post, path="/api/staff/session", tag="staff",
    responses((status=204, description="Active handler session"), (status=401, body=Problem), (status=503, body=Problem)))]
pub async fn session(
    State(auth): State<Arc<Passkeys>>,
    headers: HeaderMap,
) -> Result<StatusCode, Problem> {
    same_origin(&auth, &headers)?;
    auth.session(cookie(&headers, SESSION).ok_or(AuthError::Denied)?)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path="/api/staff/logout", tag="staff",
    responses((status=204, description="Session revoked"), (status=503, body=Problem)))]
pub async fn logout(
    State(auth): State<Arc<Passkeys>>,
    headers: HeaderMap,
) -> Result<Response, Problem> {
    same_origin(&auth, &headers)?;
    if let Some(token) = cookie(&headers, SESSION) {
        auth.logout(token).await?;
    }
    let mut response = StatusCode::NO_CONTENT.into_response();
    set_cookie(&mut response, SESSION, "", 0)?;
    set_cookie(&mut response, CHALLENGE, "", 0)?;
    Ok(response)
}
