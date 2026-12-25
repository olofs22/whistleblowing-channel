use axum::{
    Json,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

/// Error response in the RFC 9457 format.
///
/// `code` is stable, and the frontend translates it. `title` is for developers only.
#[derive(Debug, Serialize, ToSchema)]
pub struct Problem {
    status: u16,
    code: &'static str,
    title: &'static str,
}

impl Problem {
    pub fn service_unavailable() -> Self {
        Self::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "service_unavailable",
            "Service unavailable",
        )
    }

    pub fn invalid_request() -> Self {
        Self::new(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "Invalid request",
        )
    }

    pub fn payload_too_large() -> Self {
        Self::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "payload_too_large",
            "Payload too large",
        )
    }

    pub fn report_empty() -> Self {
        Self::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "report_empty",
            "The report does not say what happened",
        )
    }

    pub fn report_too_long() -> Self {
        Self::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "report_too_long",
            "A text in the report is too long",
        )
    }

    fn new(status: StatusCode, code: &'static str, title: &'static str) -> Self {
        Self {
            status: status.as_u16(),
            code,
            title,
        }
    }
}

impl IntoResponse for Problem {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        let headers = [(header::CONTENT_TYPE, "application/problem+json")];
        (status, headers, Json(self)).into_response()
    }
}

pub async fn not_found() -> Problem {
    Problem::new(StatusCode::NOT_FOUND, "not_found", "Not found")
}
