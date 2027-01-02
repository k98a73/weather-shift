pub mod authentication;
mod error;
mod handlers;

use axum::Router;
use axum::routing::{get, post};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::application::check_health::HealthCheck;
use crate::application::login::Login;
use crate::application::register::Register;
use error::ApiError;
use handlers::{auth, health};

#[derive(OpenApi)]
#[openapi(paths(health::get_health, auth::register, auth::login))]
struct ApiDoc;

pub fn router(
    demo_mode: bool,
    health_check: HealthCheck,
    register: Register,
    login: Login,
) -> Router {
    let registration = if demo_mode {
        post(async || ApiError::DemoRestricted)
    } else {
        post(auth::register).with_state(register)
    };
    Router::new()
        .route("/health", get(health::get_health).with_state(health_check))
        .route("/api/v1/auth/register", registration)
        .route("/api/v1/auth/login", post(auth::login).with_state(login))
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .fallback(async || ApiError::NotFound)
        .method_not_allowed_fallback(async || ApiError::MethodNotAllowed)
}
