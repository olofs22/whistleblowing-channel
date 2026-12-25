use std::sync::Arc;

use application::submit_report::{CaseStore, Clock, ReceiptCodes, SubmitReport};
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
};
use domain::report::{
    InvalidReport, MAX_REPORTER_IDENTITY, MAX_WHAT_HAPPENED, MAX_WHERE_AND_WHEN, Report,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::problem::Problem;

/// Room for the longest texts, even when every character takes four bytes.
pub const MAX_BODY_BYTES: usize =
    4 * (MAX_WHAT_HAPPENED + MAX_WHERE_AND_WHEN + MAX_REPORTER_IDENTITY) + 1024;

// Has no `Debug`, because the content is confidential.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SubmitReportRequest {
    #[schema(min_length = 1, max_length = 20_000)]
    what_happened: String,
    #[schema(max_length = 2_000)]
    where_and_when: Option<String>,
    /// Name or contact details. Only sent if the reporter chooses to give them.
    #[schema(max_length = 500)]
    reporter_identity: Option<String>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SubmittedReport {
    /// 20 characters. Shown once and cannot be recovered.
    receipt_code: String,
}

/// Submit a report without an account.
#[utoipa::path(
    post,
    path = "/api/reports",
    operation_id = "submitReport",
    tag = "reports",
    request_body = SubmitReportRequest,
    responses(
        (status = 201, body = SubmittedReport),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 413, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 503, body = Problem, content_type = "application/problem+json")
    )
)]
pub async fn submit<S, R, C>(
    State(submit_report): State<Arc<SubmitReport<S, R, C>>>,
    request: Result<Json<SubmitReportRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<SubmittedReport>), Problem>
where
    S: CaseStore + 'static,
    R: ReceiptCodes + 'static,
    C: Clock + 'static,
{
    // The rejection may quote the request, so it is neither logged nor returned.
    let Json(request) = request.map_err(|rejection| match rejection.status() {
        StatusCode::PAYLOAD_TOO_LARGE => Problem::payload_too_large(),
        _ => Problem::invalid_request(),
    })?;
    let report = Report::new(
        &request.what_happened,
        request.where_and_when.as_deref(),
        request.reporter_identity.as_deref(),
    )
    .map_err(|error| match error {
        InvalidReport::Empty => Problem::report_empty(),
        InvalidReport::TooLong => Problem::report_too_long(),
    })?;

    let code = submit_report.run(report).await.map_err(|error| {
        tracing::error!(%error, "a report could not be stored");
        Problem::service_unavailable()
    })?;
    Ok((
        StatusCode::CREATED,
        Json(SubmittedReport {
            receipt_code: code.as_str().to_owned(),
        }),
    ))
}
