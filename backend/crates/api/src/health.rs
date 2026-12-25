use std::sync::Arc;

use application::health::ReadinessProbe;
use axum::{Json, extract::State};
use serde::Serialize;
use utoipa::ToSchema;

use crate::problem::Problem;

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ServiceState {
    Ok,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthStatus {
    status: ServiceState,
}

const HEALTHY: HealthStatus = HealthStatus {
    status: ServiceState::Ok,
};

/// The process is running.
#[utoipa::path(
    get,
    path = "/api/health/live",
    operation_id = "getLiveness",
    tag = "health",
    responses((status = 200, body = HealthStatus))
)]
pub async fn live() -> Json<HealthStatus> {
    Json(HEALTHY)
}

/// The service can handle requests.
#[utoipa::path(
    get,
    path = "/api/health/ready",
    operation_id = "getReadiness",
    tag = "health",
    responses(
        (status = 200, body = HealthStatus),
        (status = 503, body = Problem, content_type = "application/problem+json")
    )
)]
pub async fn ready<P: ReadinessProbe + 'static>(
    State(probe): State<Arc<P>>,
) -> Result<Json<HealthStatus>, Problem> {
    if probe.is_ready().await {
        Ok(Json(HEALTHY))
    } else {
        Err(Problem::service_unavailable())
    }
}
