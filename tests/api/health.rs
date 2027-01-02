use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{AssertSqlSafe, ConnectOptions, Connection};

use crate::support::{TestApp, assert_problem};

#[sqlx::test(migrations = false)]
async fn returns_200_after_migrations_ran(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;

    assert_eq!(app.get("/health").await.status(), 200);
    let mut connection = database.connect().await.unwrap();
    sqlx::query("SELECT version FROM _sqlx_migrations")
        .execute(&mut connection)
        .await
        .unwrap();
    connection.close().await.unwrap();
}

#[sqlx::test(migrations = false)]
async fn returns_503_when_the_database_goes_away(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    assert_eq!(app.get("/health").await.status(), 200);

    let name = database.get_database().unwrap();
    let mut server = database
        .clone()
        .database("postgres")
        .connect()
        .await
        .unwrap();
    sqlx::query(AssertSqlSafe(format!(
        r#"DROP DATABASE "{name}" WITH (FORCE)"#
    )))
    .execute(&mut server)
    .await
    .unwrap();

    assert_problem(
        app.get("/health").await,
        503,
        "Service Unavailable",
        "unavailable",
    )
    .await;
}
