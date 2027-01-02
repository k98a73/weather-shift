pub mod authentication;
mod error;
mod handlers;

use axum::Router;
use axum::extract::FromRef;
use axum::routing::{get, post};
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};
use utoipa_swagger_ui::SwaggerUi;

use crate::application::authenticate::Authenticate;
use crate::application::check_health::HealthCheck;
use crate::application::events::Events;
use crate::application::login::Login;
use crate::application::register::Register;
use error::ApiError;
use handlers::{auth, events, health};

#[derive(OpenApi)]
#[openapi(
    paths(
        health::get_health,
        auth::register,
        auth::login,
        events::list_events,
        events::create_event,
        events::get_event,
        events::update_event,
        events::delete_event,
    ),
    modifiers(&BearerAuth)
)]
struct ApiDoc;

struct BearerAuth;

impl Modify for BearerAuth {
    fn modify(&self, document: &mut utoipa::openapi::OpenApi) {
        let scheme = HttpBuilder::new()
            .scheme(HttpAuthScheme::Bearer)
            .bearer_format("JWT")
            .build();
        document
            .components
            .get_or_insert_default()
            .add_security_scheme("bearer", SecurityScheme::Http(scheme));
    }
}

#[derive(Clone)]
struct EventsState {
    authenticate: Authenticate,
    events: Events,
}

impl FromRef<EventsState> for Authenticate {
    fn from_ref(state: &EventsState) -> Self {
        state.authenticate.clone()
    }
}

impl FromRef<EventsState> for Events {
    fn from_ref(state: &EventsState) -> Self {
        state.events.clone()
    }
}

pub fn router(
    demo_mode: bool,
    health_check: HealthCheck,
    register: Register,
    login: Login,
    authenticate: Authenticate,
    events: Events,
) -> Router {
    let registration = if demo_mode {
        post(async || ApiError::DemoRestricted)
    } else {
        post(auth::register).with_state(register)
    };
    let event_routes = Router::new()
        .route(
            "/api/v1/events",
            get(events::list_events).post(events::create_event),
        )
        .route(
            "/api/v1/events/{id}",
            get(events::get_event)
                .patch(events::update_event)
                .delete(events::delete_event),
        )
        .with_state(EventsState {
            authenticate,
            events,
        });
    Router::new()
        .route("/health", get(health::get_health).with_state(health_check))
        .route("/api/v1/auth/register", registration)
        .route("/api/v1/auth/login", post(auth::login).with_state(login))
        .merge(event_routes)
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .fallback(async || ApiError::NotFound)
        .method_not_allowed_fallback(async || ApiError::MethodNotAllowed)
}
