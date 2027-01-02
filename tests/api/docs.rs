use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

use crate::support::{TestApp, json};

#[sqlx::test(migrations = false)]
async fn swagger_ui_shows_the_openapi_document(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;

    let page = app.get("/swagger-ui").await;
    assert_eq!(page.status(), 200);
    assert!(page.text().await.unwrap().contains(r#"id="swagger-ui""#));
    let script = app.get("/swagger-ui/swagger-initializer.js").await;
    assert!(
        script
            .text()
            .await
            .unwrap()
            .contains("/api-docs/openapi.json")
    );

    let document = json(app.get("/api-docs/openapi.json").await).await;
    let responses = &document["paths"]["/health"]["get"]["responses"];
    assert!(responses["200"].is_object());
    let problem = &responses["503"]["content"]["application/problem+json"]["schema"]["$ref"];
    assert_eq!(problem, "#/components/schemas/Problem");
}
