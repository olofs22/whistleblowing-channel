use crate::follow_up::CaseMessage;
use crate::problem::Problem;
use application::{
    handler::{HandlerCases, SessionHash},
    ports::Clock,
};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State, rejection::JsonRejection},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::post,
};
use chrono::NaiveDate;
use domain::{
    deadlines,
    message::{InvalidMessage, MessageText},
};
use infrastructure::passkeys::{AuthError, CHALLENGE_SECONDS, Passkeys, SESSION_SECONDS};
use infrastructure::{case_store::EncryptedCaseStore, clock::SystemClock};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;
use utoipa::ToSchema;

const CHALLENGE: &str = "__Host-staff-challenge";
const SESSION: &str = "__Host-staff-session";

type Dashboard = (Arc<Passkeys>, EncryptedCaseStore);

pub fn routes(auth: Passkeys, cases: EncryptedCaseStore) -> Router {
    let auth = Arc::new(auth);
    let dashboard = Router::new()
        .route("/api/staff/cases", post(assigned_cases))
        .route("/api/staff/case", post(handler_case))
        .route("/api/staff/reply", post(reply))
        .with_state((auth.clone(), cases));
    Router::new()
        .route("/api/staff/start", post(start))
        .route("/api/staff/finish", post(finish))
        .route("/api/staff/session", post(session))
        .route("/api/staff/logout", post(logout))
        .with_state(auth)
        .merge(dashboard)
        .layer(DefaultBodyLimit::max(65536))
        .layer(axum::middleware::map_response(
            |mut response: Response| async move {
                response
                    .headers_mut()
                    .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
                response
            },
        ))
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

async fn verified(auth: &Passkeys, headers: &HeaderMap) -> Result<SessionHash, Problem> {
    same_origin(auth, headers)?;
    Ok(auth
        .session(cookie(headers, SESSION).ok_or(AuthError::Denied)?)
        .await?)
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AssignedCase {
    id: String,
    received_on: NaiveDate,
    acknowledgement_due: NaiveDate,
    feedback_due: NaiveDate,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CaseRequest {
    id: String,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StaffCase {
    dates: AssignedCase,
    what_happened: String,
    where_and_when: Option<String>,
    reporter_identity: Option<String>,
    messages: Vec<CaseMessage>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ReplyRequest {
    id: String,
    #[schema(min_length = 1, max_length = 5000)]
    text: String,
}

#[utoipa::path(post,path="/api/staff/cases",tag="staff",operation_id="assignedCases",
 responses((status=200,body=[AssignedCase]),(status=401,body=Problem),(status=503,body=Problem)))]
pub async fn assigned_cases(
    State((auth, store)): State<Dashboard>,
    headers: HeaderMap,
) -> Result<Json<Vec<AssignedCase>>, Problem> {
    let session = verified(&auth, &headers).await?;
    let list = store
        .assigned(&session)
        .await
        .map_err(|_| Problem::service_unavailable())?;
    Ok(Json(
        list.into_iter()
            .map(|(id, received_on)| AssignedCase {
                id: id.to_string(),
                received_on,
                acknowledgement_due: deadlines::acknowledgement_due(received_on),
                feedback_due: deadlines::feedback_due(received_on, None),
            })
            .collect(),
    ))
}

#[utoipa::path(post,path="/api/staff/case",tag="staff",operation_id="handlerCase",request_body=CaseRequest,
 responses((status=200,body=StaffCase),(status=401,body=Problem),(status=404,body=Problem),(status=503,body=Problem)))]
pub async fn handler_case(
    State((auth, store)): State<Dashboard>,
    headers: HeaderMap,
    body: Result<Json<CaseRequest>, JsonRejection>,
) -> Result<Json<StaffCase>, Problem> {
    let session = verified(&auth, &headers).await?;
    let id = body?.id.parse().map_err(|_| Problem::case_not_found())?;
    let view = store
        .read_case(&session, id)
        .await
        .map_err(|_| Problem::service_unavailable())?
        .ok_or_else(Problem::case_not_found)?;
    Ok(Json(StaffCase {
        dates: AssignedCase {
            id: id.to_string(),
            received_on: view.received_on,
            acknowledgement_due: view.acknowledgement_due,
            feedback_due: view.feedback_due,
        },
        what_happened: view.report.what_happened().to_owned(),
        where_and_when: view.report.where_and_when().map(str::to_owned),
        reporter_identity: view.report.reporter_identity().map(str::to_owned),
        messages: view.messages.into_iter().map(Into::into).collect(),
    }))
}

#[utoipa::path(post,path="/api/staff/reply",tag="staff",request_body=ReplyRequest,
 responses((status=204,description="Reply sent"),(status=401,body=Problem),(status=404,body=Problem),(status=422,body=Problem),(status=503,body=Problem)))]
pub async fn reply(
    State((auth, store)): State<Dashboard>,
    headers: HeaderMap,
    body: Result<Json<ReplyRequest>, JsonRejection>,
) -> Result<StatusCode, Problem> {
    let session = verified(&auth, &headers).await?;
    let Json(input) = body?;
    let id = input.id.parse().map_err(|_| Problem::case_not_found())?;
    let text = MessageText::new(&input.text).map_err(|error| match error {
        InvalidMessage::Empty => Problem::message_empty(),
        InvalidMessage::TooLong => Problem::message_too_long(),
    })?;
    if !store
        .reply(&session, id, text, SystemClock.today())
        .await
        .map_err(|_| Problem::service_unavailable())?
    {
        return Err(Problem::case_not_found());
    }
    Ok(StatusCode::NO_CONTENT)
}
