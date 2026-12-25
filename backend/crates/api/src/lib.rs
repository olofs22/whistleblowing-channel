//! HTTP interface.

pub mod config;
mod health;
mod problem;

use std::sync::Arc;

use application::health::ReadinessProbe;
use axum::{Router, routing::get};
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    info(title = "Whistleblowing channel API", version = "0.1.0"),
    paths(health::live, health::ready),
    tags((name = "health", description = "Service status"))
)]
pub struct ApiDoc;

pub fn router<P: ReadinessProbe + 'static>(probe: Arc<P>) -> Router {
    Router::new()
        .route("/api/health/live", get(health::live))
        .route("/api/health/ready", get(health::ready::<P>))
        .fallback(problem::not_found)
        .with_state(probe)
        // Logs method, path, status and latency, but never client addresses or headers (ADR 0005).
        .layer(TraceLayer::new_for_http())
}

#[cfg(test)]
mod tests {
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode, header},
    };
    use serde_json::Value;
    use tower::ServiceExt;

    use super::*;

    struct FakeProbe(bool);

    impl ReadinessProbe for FakeProbe {
        async fn is_ready(&self) -> bool {
            self.0
        }
    }

    async fn get_json(ready: bool, path: &str) -> (StatusCode, String, Value) {
        let request = Request::get(path).body(Body::empty()).unwrap();
        let response = router(Arc::new(FakeProbe(ready)))
            .oneshot(request)
            .await
            .unwrap();
        let status = response.status();
        let content_type = response.headers()[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .to_owned();
        let body = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
        (status, content_type, serde_json::from_slice(&body).unwrap())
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
}
