use reqwest::Method;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

use crate::support::{TestApp, assert_problem};

#[sqlx::test(migrations = false)]
async fn unknown_path_is_not_found(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;

    let response = app.get("/api/v1/unknown").await;

    assert_problem(response, 404, "Not Found", "not_found").await;
}

#[sqlx::test(migrations = false)]
async fn unsupported_method_is_not_allowed(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;

    let response = app.request(Method::POST, "/health").await;

    assert_eq!(response.headers()["allow"], "GET,HEAD");
    assert_problem(response, 405, "Method Not Allowed", "method_not_allowed").await;
}
