use axum::extract::State;

use crate::application::check_health::HealthCheck;
use crate::presentation::error::{ApiError, Problem};

/// DB との疎通を確認する
#[utoipa::path(
    get,
    path = "/health",
    responses(
        (status = 200, description = "マイグレーションが完了し、DB に接続できる"),
        (status = 503, description = "DB に接続できない（`unavailable`）", body = Problem, content_type = "application/problem+json"),
    )
)]
pub async fn get_health(State(health_check): State<HealthCheck>) -> Result<(), ApiError> {
    Ok(health_check.run().await?)
}
