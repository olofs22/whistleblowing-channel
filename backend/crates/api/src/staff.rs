use crate::follow_up::{CaseMessage, Deadlines, MessageKind};
use crate::problem::Problem;
use application::{
    follow_up::AddedMessage,
    handler::{AssignedCases, HandlerCases, SessionHash, by_deadline},
    ports::{Clock, PortError},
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
    deadlines::{CaseDates, CaseDeadlines},
    message::{InvalidMessage, MessageText},
};
use infrastructure::passkeys::{AuthError, CHALLENGE_SECONDS, Passkeys, SESSION_SECONDS};
use infrastructure::{case_store::EncryptedCaseStore, clock::SystemClock};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;
use utoipa::ToSchema;
use uuid::Uuid;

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
            AuthError::Unavailable(error) => {
                tracing::error!(%error, "staff authentication failed to run");
                Problem::service_unavailable()
            }
        }
    }
}

fn store_failed(error: PortError) -> Problem {
    tracing::error!(%error, "a case could not be read or changed by a handler");
    Problem::service_unavailable()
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
    deadlines: Deadlines,
}

impl AssignedCase {
    fn new(id: Uuid, dates: CaseDates, deadlines: CaseDeadlines) -> Self {
        Self {
            id: id.to_string(),
            received_on: dates.received,
            deadlines: deadlines.into(),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct AssignedCaseList {
    /// The nearest open deadline first.
    cases: Vec<AssignedCase>,
    /// IDs of assigned cases whose stored data is damaged. They cannot be opened.
    damaged: Vec<String>,
}

impl AssignedCaseList {
    fn new(list: AssignedCases, today: NaiveDate) -> Self {
        Self {
            cases: by_deadline(list.readable, today)
                .into_iter()
                .map(|(id, dates, deadlines)| AssignedCase::new(id, dates, deadlines))
                .collect(),
            damaged: list
                .damaged
                .into_iter()
                .map(|(id, error)| {
                    tracing::error!(case = %id, %error, "an assigned case is damaged");
                    id.to_string()
                })
                .collect(),
        }
    }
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
    kind: MessageKind,
    #[schema(min_length = 1, max_length = 5000)]
    text: String,
}

#[utoipa::path(post,path="/api/staff/cases",tag="staff",operation_id="assignedCases",
 responses((status=200,body=AssignedCaseList),(status=401,body=Problem),(status=503,body=Problem)))]
pub async fn assigned_cases(
    State((auth, store)): State<Dashboard>,
    headers: HeaderMap,
) -> Result<Json<AssignedCaseList>, Problem> {
    let session = verified(&auth, &headers).await?;
    let list = store.assigned(&session).await.map_err(store_failed)?;
    Ok(Json(AssignedCaseList::new(list, SystemClock.today())))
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
        .map_err(store_failed)?
        .ok_or_else(Problem::case_not_found)?;
    Ok(Json(StaffCase {
        dates: AssignedCase::new(id, view.dates, view.dates.deadlines(SystemClock.today())),
        what_happened: view.report.what_happened().to_owned(),
        where_and_when: view.report.where_and_when().map(str::to_owned),
        reporter_identity: view.report.reporter_identity().map(str::to_owned),
        messages: view.messages.into_iter().map(Into::into).collect(),
    }))
}

#[utoipa::path(post,path="/api/staff/reply",tag="staff",request_body=ReplyRequest,
 responses((status=204,description="Reply sent"),(status=401,body=Problem),(status=404,body=Problem),(status=409,body=Problem),(status=422,body=Problem),(status=503,body=Problem)))]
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
    let result = store
        .reply(&session, id, input.kind.into(), text, SystemClock.today())
        .await
        .map_err(store_failed)?;
    reply_answer(result)
}

fn reply_answer(result: AddedMessage) -> Result<StatusCode, Problem> {
    match result {
        AddedMessage::Added => Ok(StatusCode::NO_CONTENT),
        AddedMessage::CaseNotFound => Err(Problem::case_not_found()),
        AddedMessage::AlreadyAcknowledged => Err(Problem::already_acknowledged()),
        AddedMessage::CaseFull => Err(store_failed(PortError::new(
            "a reply was taken for a message from the reporter",
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logging::capture;

    #[test]
    fn failures_are_logged_but_not_shown_to_the_client() {
        let logs = capture("info", || {
            let problem = store_failed(PortError::new("store cause"));
            assert_eq!(
                problem.into_response().status(),
                StatusCode::SERVICE_UNAVAILABLE
            );
            let problem: Problem = AuthError::Unavailable(PortError::new("auth cause")).into();
            assert_eq!(
                problem.into_response().status(),
                StatusCode::SERVICE_UNAVAILABLE
            );
        });
        assert!(logs.contains("store cause") && logs.contains("auth cause"));
    }

    #[test]
    fn a_second_acknowledgement_is_a_conflict_and_not_a_failure() {
        let status = |result| match reply_answer(result) {
            Ok(status) => status,
            Err(problem) => problem.into_response().status(),
        };
        assert_eq!(status(AddedMessage::Added), StatusCode::NO_CONTENT);
        assert_eq!(status(AddedMessage::CaseNotFound), StatusCode::NOT_FOUND);
        assert_eq!(
            status(AddedMessage::AlreadyAcknowledged),
            StatusCode::CONFLICT
        );
    }

    #[test]
    fn a_damaged_case_is_listed_without_dates_and_logged() {
        let id = "00000000-0000-0000-0000-000000000001";
        let logs = capture("info", || {
            let dates = CaseDates {
                received: "2027-01-10".parse().unwrap(),
                acknowledged: None,
                feedback: None,
            };
            let list = AssignedCaseList::new(
                AssignedCases {
                    readable: vec![(Uuid::from_u128(2), dates)],
                    damaged: vec![(id.parse().unwrap(), PortError::new("wrong key"))],
                },
                dates.received,
            );
            assert_eq!(list.cases.len(), 1);
            assert_eq!(list.damaged, [id]);
        });
        assert!(logs.contains(id) && logs.contains("wrong key"));
    }
}
