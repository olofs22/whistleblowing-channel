use axum::{
    Json,
    extract::rejection::JsonRejection,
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

    /// The same answer for a wrong code and for one that cannot be a code.
    pub fn case_not_found() -> Self {
        Self::new(StatusCode::NOT_FOUND, "case_not_found", "Case not found")
    }

    pub fn case_full() -> Self {
        Self::new(
            StatusCode::CONFLICT,
            "case_full",
            "The case cannot hold more messages from the reporter",
        )
    }

    pub fn already_acknowledged() -> Self {
        Self::new(
            StatusCode::CONFLICT,
            "already_acknowledged",
            "The receipt of the report has already been acknowledged",
        )
    }

    pub fn message_empty() -> Self {
        Self::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "message_empty",
            "The message is empty",
        )
    }

    pub fn message_too_long() -> Self {
        Self::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "message_too_long",
            "The message is too long",
        )
    }

    pub(crate) fn new(status: StatusCode, code: &'static str, title: &'static str) -> Self {
        Self {
            status: status.as_u16(),
            code,
            title,
        }
    }
}

/// The rejection may quote the request, so it is neither logged nor returned.
impl From<JsonRejection> for Problem {
    fn from(rejection: JsonRejection) -> Self {
        match rejection.status() {
            StatusCode::PAYLOAD_TOO_LARGE => Self::payload_too_large(),
            _ => Self::invalid_request(),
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
