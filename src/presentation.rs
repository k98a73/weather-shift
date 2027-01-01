mod error;
mod handlers;

use axum::Router;
use axum::routing::get;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::application::check_health::HealthCheck;
use error::ApiError;
use handlers::health;

#[derive(OpenApi)]
#[openapi(paths(health::get_health))]
struct ApiDoc;

pub fn router(health_check: HealthCheck) -> Router {
    Router::new()
        .route("/health", get(health::get_health))
        .with_state(health_check)
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .fallback(async || ApiError::NotFound)
        .method_not_allowed_fallback(async || ApiError::MethodNotAllowed)
}
