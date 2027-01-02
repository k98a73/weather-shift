use std::process::Output;
use std::time::Duration;

use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{ConnectOptions, Connection};
use tokio::process::Command;
use weather_shift::app;

use crate::support::{SHORTEST_JWT_SECRET, TestApp, jwt_secret};

async fn run_until_exit(command: &mut Command) -> Output {
    let output = command.kill_on_drop(true).output();
    tokio::time::timeout(Duration::from_secs(30), output)
        .await
        .expect("the process should exit")
        .unwrap()
}

fn binary() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_weather-shift"));
    command
        .env("BIND_ADDRESS", "127.0.0.1:0")
        .env("JWT_SECRET", SHORTEST_JWT_SECRET);
    command
}

#[tokio::test]
async fn exits_with_failure_when_the_database_is_unreachable() {
    let output = run_until_exit(binary().env("DATABASE_URL", "postgres://127.0.0.1:1/none")).await;

    assert!(!output.status.success());
}

#[tokio::test]
async fn exits_with_failure_when_the_database_url_is_missing() {
    let output = run_until_exit(binary().env_remove("DATABASE_URL")).await;

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("DATABASE_URL"));
}

#[tokio::test]
async fn exits_with_failure_when_the_jwt_secret_is_missing_or_short() {
    let mut missing = binary();
    missing.env_remove("JWT_SECRET");
    let mut short = binary();
    short.env("JWT_SECRET", &SHORTEST_JWT_SECRET[1..]);

    for command in [&mut missing, &mut short] {
        let output =
            run_until_exit(command.env("DATABASE_URL", "postgres://127.0.0.1:1/none")).await;

        assert!(!output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("JWT_SECRET"));
        assert!(!stderr.contains(&SHORTEST_JWT_SECRET[1..]));
    }
}

async fn record_migration(database: &PgConnectOptions, version: i64, success: bool) {
    let mut connection = database.connect().await.unwrap();
    sqlx::query(
        "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
         VALUES ($1, 'test', $2, '', 0)",
    )
    .bind(version)
    .bind(success)
    .execute(&mut connection)
    .await
    .unwrap();
    connection.close().await.unwrap();
}

#[sqlx::test(migrations = false)]
async fn does_not_start_when_a_migration_failed(_: PgPoolOptions, database: PgConnectOptions) {
    drop(TestApp::start(&database).await);
    record_migration(&database, i64::MAX, false).await;

    assert!(
        app::build(database.to_url_lossy().as_str(), &jwt_secret(), false)
            .await
            .is_err()
    );
}

#[sqlx::test(migrations = false)]
async fn starts_after_a_newer_revision_migrated(_: PgPoolOptions, database: PgConnectOptions) {
    drop(TestApp::start(&database).await);
    record_migration(&database, i64::MAX, true).await;

    let app = TestApp::start(&database).await;

    assert_eq!(app.get("/health").await.status(), 200);
}

#[tokio::test]
async fn rejects_invalid_demo_mode() {
    let output = run_until_exit(
        binary()
            .env("DEMO_MODE", "treu")
            .env("DATABASE_URL", "postgres://127.0.0.1:1/none"),
    )
    .await;
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("DEMO_MODE"));
}
