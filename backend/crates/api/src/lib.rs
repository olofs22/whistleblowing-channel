//! HTTP interface.

pub mod config;
mod follow_up;
mod health;
pub mod logging;
mod problem;
mod reports;
pub mod staff;

use std::sync::Arc;

use application::{
    follow_up::{FollowUp, ReporterCases},
    health::ReadinessProbe,
    ports::{Clock, ReceiptCodes},
    submit_report::{CaseStore, SubmitReport},
};
use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{get, post},
};
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    info(title = "Whistleblowing channel API", version = "0.1.0"),
    paths(
        health::live,
        health::ready,
        reports::submit,
        follow_up::view,
        follow_up::send_message,
        staff::start, staff::finish, staff::session, staff::logout,
        staff::assigned_cases, staff::handler_case, staff::reply
    ),
    tags(
        (name = "health", description = "Service status"),
        (name = "reports", description = "For reporters, without an account")
    )
)]
pub struct ApiDoc;

pub fn router<P, S, R, C>(
    probe: Arc<P>,
    submit_report: Arc<SubmitReport<S, R, C>>,
    follow_up: Arc<FollowUp<S, R, C>>,
) -> Router
where
    P: ReadinessProbe + 'static,
    S: CaseStore + ReporterCases + 'static,
    R: ReceiptCodes + 'static,
    C: Clock + 'static,
{
    let reports = Router::new()
        .route("/api/reports", post(reports::submit::<S, R, C>))
        .with_state(submit_report);
    let follow_up = Router::new()
        .route("/api/follow-up", post(follow_up::view::<S, R, C>))
        .route(
            "/api/follow-up/messages",
            post(follow_up::send_message::<S, R, C>),
        )
        .with_state(follow_up);

    Router::new()
        .route("/api/health/live", get(health::live))
        .route("/api/health/ready", get(health::ready::<P>))
        .with_state(probe)
        .merge(reports)
        .merge(follow_up)
        .layer(DefaultBodyLimit::max(reports::MAX_BODY_BYTES))
        .fallback(problem::not_found)
        // Logs method, path, status and latency, but never client addresses or headers (ADR 0005).
        .layer(TraceLayer::new_for_http())
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use application::{
        follow_up::{AddedMessage, Message, StoredCase},
        ports::{PortError, ReceiptCodeHash},
        submit_report::NewCase,
    };
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode, header},
    };
    use chrono::NaiveDate;
    use domain::{
        message::{Author, MessageKind, MessageText},
        receipt_code::ReceiptCode,
    };
    use serde_json::{Value, json};
    use tower::ServiceExt;

    use super::*;

    struct FakeProbe(bool);

    impl ReadinessProbe for FakeProbe {
        async fn is_ready(&self) -> bool {
            self.0
        }
    }

    #[derive(Clone, Default)]
    struct FakeStore {
        cases: Arc<Mutex<Vec<NewCase>>>,
        messages: Arc<Mutex<Vec<Message>>>,
        broken: bool,
        full: bool,
    }

    impl CaseStore for FakeStore {
        async fn create(&self, case: NewCase) -> Result<(), PortError> {
            if self.broken {
                return Err(PortError::new("broken"));
            }
            self.cases.lock().unwrap().push(case);
            Ok(())
        }
    }

    /// Has one case, with the code of 20 ones.
    impl ReporterCases for FakeStore {
        async fn find(&self, code: ReceiptCodeHash) -> Result<Option<StoredCase>, PortError> {
            if self.broken {
                return Err(PortError::new("broken"));
            }
            Ok((code.0[0] == b'1').then(|| StoredCase {
                received_on: FakeClock.today(),
                messages: self.messages.lock().unwrap().clone(),
            }))
        }
        async fn add_message(
            &self,
            code: ReceiptCodeHash,
            message: Message,
        ) -> Result<AddedMessage, PortError> {
            if code.0[0] != b'1' {
                return Ok(AddedMessage::CaseNotFound);
            }
            if self.full {
                return Ok(AddedMessage::CaseFull);
            }
            self.messages.lock().unwrap().push(message);
            Ok(AddedMessage::Added)
        }
    }

    #[derive(Clone)]
    struct FakeCodes;

    impl ReceiptCodes for FakeCodes {
        fn generate(&self) -> Result<ReceiptCode, PortError> {
            Ok(ReceiptCode::from_random([1; 20]))
        }
        fn hash(&self, code: &ReceiptCode) -> ReceiptCodeHash {
            ReceiptCodeHash([code.as_str().as_bytes()[0]; 32])
        }
    }

    #[derive(Clone)]
    struct FakeClock;

    impl Clock for FakeClock {
        fn today(&self) -> NaiveDate {
            "2027-01-10".parse().unwrap()
        }
    }

    async fn send(
        ready: bool,
        store: FakeStore,
        request: Request<Body>,
    ) -> (StatusCode, String, Value) {
        let app = router(
            Arc::new(FakeProbe(ready)),
            Arc::new(SubmitReport::new(store.clone(), FakeCodes, FakeClock)),
            Arc::new(FollowUp::new(store, FakeCodes, FakeClock)),
        );
        let response = app.oneshot(request).await.unwrap();
        let status = response.status();
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .map(|value| value.to_str().unwrap().to_owned())
            .unwrap_or_default();
        let body = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
        // An empty body reads as null.
        let body = serde_json::from_slice(&body).unwrap_or_default();
        (status, content_type, body)
    }

    async fn get_json(ready: bool, path: &str) -> (StatusCode, String, Value) {
        let request = Request::get(path).body(Body::empty()).unwrap();
        send(ready, FakeStore::default(), request).await
    }

    async fn post_report(store: &FakeStore, body: String) -> (StatusCode, String, Value) {
        post_json(store, "/api/reports", body).await
    }

    async fn post_json(store: &FakeStore, path: &str, body: String) -> (StatusCode, String, Value) {
        let request = Request::post(path)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body))
            .unwrap();
        send(true, store.clone(), request).await
    }

    #[tokio::test]
    async fn live_does_not_depend_on_the_database() {
        let (status, _, body) = get_json(false, "/api/health/live").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ok");
    }

    #[tokio::test]
    async fn ready_when_the_database_is_reachable() {
        let (status, _, body) = get_json(true, "/api/health/ready").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ok");
    }

    #[tokio::test]
    async fn not_ready_is_reported_as_a_problem() {
        let (status, content_type, body) = get_json(false, "/api/health/ready").await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(content_type, "application/problem+json");
        assert_eq!(body["code"], "service_unavailable");
    }

    #[tokio::test]
    async fn unknown_paths_are_reported_as_a_problem() {
        let (status, content_type, body) = get_json(true, "/api/unknown").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(content_type, "application/problem+json");
        assert_eq!(body["code"], "not_found");
    }

    #[tokio::test]
    async fn a_submitted_report_is_stored_and_gives_a_receipt_code() {
        let store = FakeStore::default();
        let body = json!({ "whatHappened": "Bribes", "whereAndWhen": "The warehouse" });
        let (status, _, body) = post_report(&store, body.to_string()).await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(body, json!({ "receiptCode": "1".repeat(20) }));

        let cases = store.cases.lock().unwrap();
        assert_eq!(cases[0].report.what_happened(), "Bribes");
        assert_eq!(cases[0].report.where_and_when(), Some("The warehouse"));
        assert_eq!(cases[0].report.reporter_identity(), None);
    }

    #[tokio::test]
    async fn invalid_reports_are_rejected_without_repeating_their_content() {
        let too_long = "a".repeat(domain::report::MAX_WHAT_HAPPENED + 1);
        for (body, status, code) in [
            ("{\"secret\"".to_owned(), 400, "invalid_request"),
            (
                json!({ "whatHappened": "x", "secret": 1 }).to_string(),
                400,
                "invalid_request",
            ),
            (
                json!({ "whatHappened": "  " }).to_string(),
                422,
                "report_empty",
            ),
            (
                json!({ "whatHappened": too_long }).to_string(),
                422,
                "report_too_long",
            ),
            (
                "x".repeat(reports::MAX_BODY_BYTES + 1),
                413,
                "payload_too_large",
            ),
        ] {
            let store = FakeStore::default();
            let (actual, content_type, problem) = post_report(&store, body).await;
            assert_eq!(actual.as_u16(), status);
            assert_eq!(content_type, "application/problem+json");
            assert_eq!(problem["code"], code);
            assert!(!problem.to_string().contains("secret"));
            assert!(store.cases.lock().unwrap().is_empty());
        }
    }

    #[tokio::test]
    async fn the_longest_report_fits_in_a_request() {
        use domain::report::{MAX_REPORTER_IDENTITY, MAX_WHAT_HAPPENED, MAX_WHERE_AND_WHEN};
        let body = json!({
            "whatHappened": "😀".repeat(MAX_WHAT_HAPPENED),
            "whereAndWhen": "😀".repeat(MAX_WHERE_AND_WHEN),
            "reporterIdentity": "😀".repeat(MAX_REPORTER_IDENTITY),
        });
        let (status, _, _) = post_report(&FakeStore::default(), body.to_string()).await;
        assert_eq!(status, StatusCode::CREATED);
    }

    #[tokio::test]
    async fn no_receipt_code_is_given_when_the_report_was_not_stored() {
        let store = FakeStore {
            broken: true,
            ..FakeStore::default()
        };
        let body = json!({ "whatHappened": "Bribes" });
        let (status, _, body) = post_report(&store, body.to_string()).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["code"], "service_unavailable");
        assert!(body.get("receiptCode").is_none());
    }

    const CODE: &str = "1111-1111-1111-1111-1111";

    #[tokio::test]
    async fn a_reporter_can_send_a_message_and_see_the_case() {
        let store = FakeStore::default();
        store.messages.lock().unwrap().push(Message {
            author: Author::CaseHandler,
            kind: MessageKind::Acknowledgement,
            sent_on: FakeClock.today(),
            text: MessageText::new("Which warehouse?").unwrap(),
        });
        let message = json!({ "receiptCode": CODE, "text": " The old one " }).to_string();
        let (status, _, body) = post_json(&store, "/api/follow-up/messages", message).await;
        assert_eq!((status, body), (StatusCode::NO_CONTENT, Value::Null));

        let request = json!({ "receiptCode": CODE }).to_string();
        let (status, _, body) = post_json(&store, "/api/follow-up", request).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            body,
            json!({
                "receivedOn": "2027-01-10",
                "deadlines": {
                    "acknowledgement": { "due": "2027-01-17", "doneOn": "2027-01-10", "status": "met" },
                    "feedback": { "due": "2027-04-10", "status": "open" },
                },
                "messages": [
                    {
                        "author": "case_handler",
                        "kind": "acknowledgement",
                        "sentOn": "2027-01-10",
                        "text": "Which warehouse?",
                    },
                    {
                        "author": "reporter",
                        "kind": "message",
                        "sentOn": "2027-01-10",
                        "text": "The old one",
                    },
                ],
            })
        );
    }

    #[tokio::test]
    async fn follow_up_errors_are_problems_and_do_not_repeat_the_request() {
        let too_long = "secret".repeat(1_000);
        for (path, body, status, code) in [
            (
                "",
                json!({ "receiptCode": "2222-2222-2222-2222-2222" }),
                404,
                "case_not_found",
            ),
            (
                "",
                json!({ "receiptCode": "secret" }),
                404,
                "case_not_found",
            ),
            ("", json!({ "secret": 1 }), 400, "invalid_request"),
            (
                "/messages",
                json!({ "receiptCode": "secret", "text": "x" }),
                404,
                "case_not_found",
            ),
            (
                "/messages",
                json!({ "receiptCode": CODE, "text": " " }),
                422,
                "message_empty",
            ),
            (
                "/messages",
                json!({ "receiptCode": CODE, "text": too_long }),
                422,
                "message_too_long",
            ),
        ] {
            let store = FakeStore::default();
            let path = format!("/api/follow-up{path}");
            let (actual, content_type, problem) = post_json(&store, &path, body.to_string()).await;
            assert_eq!(actual.as_u16(), status);
            assert_eq!(content_type, "application/problem+json");
            assert_eq!(problem["code"], code);
            assert!(!problem.to_string().contains("secret"));
            assert!(store.messages.lock().unwrap().is_empty());
        }
    }

    #[tokio::test]
    async fn a_full_case_has_its_own_error() {
        let store = FakeStore {
            full: true,
            ..FakeStore::default()
        };
        let message = json!({ "receiptCode": CODE, "text": "Hi" }).to_string();
        let (status, _, body) = post_json(&store, "/api/follow-up/messages", message).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["code"], "case_full");
    }

    #[tokio::test]
    async fn a_storage_failure_is_not_reported_as_a_wrong_code() {
        let store = FakeStore {
            broken: true,
            ..FakeStore::default()
        };
        let request = json!({ "receiptCode": CODE }).to_string();
        let (status, _, body) = post_json(&store, "/api/follow-up", request).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["code"], "service_unavailable");
    }
}
