use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

use crate::support::{self, TestApp};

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

    let document = support::json(app.get("/api-docs/openapi.json").await).await;
    let responses = &document["paths"]["/health"]["get"]["responses"];
    assert!(responses["200"].is_object());
    let problem = &responses["503"]["content"]["application/problem+json"]["schema"]["$ref"];
    assert_eq!(problem, "#/components/schemas/Problem");
}

#[sqlx::test(migrations = false)]
async fn openapi_documents_authentication(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;

    let document = support::json(app.get("/api-docs/openapi.json").await).await;

    for (path, success, errors) in [
        ("/api/v1/auth/register", "201", ["400", "409", "503"]),
        ("/api/v1/auth/login", "200", ["400", "401", "503"]),
    ] {
        let responses = &document["paths"][path]["post"]["responses"];
        assert!(responses[success]["content"]["application/json"].is_object());
        for status in errors {
            let problem =
                &responses[status]["content"]["application/problem+json"]["schema"]["$ref"];
            assert_eq!(problem, "#/components/schemas/Problem", "{path} {status}");
        }
    }
    assert_eq!(
        document["paths"]["/api/v1/auth/register"]["post"]["responses"]["403"]["content"]["application/problem+json"]
            ["schema"]["$ref"],
        "#/components/schemas/Problem"
    );
    let schemas = &document["components"]["schemas"];
    let register = &schemas["RegisterRequest"];
    assert_eq!(
        register["required"],
        json!(["name", "email", "password", "role"])
    );
    assert_eq!(register["properties"]["name"]["minLength"], 1);
    assert_eq!(register["properties"]["name"]["maxLength"], 100);
    assert_eq!(schemas["Role"]["enum"], json!(["organizer", "participant"]));
    for request in [register, &schemas["LoginRequest"]] {
        assert_eq!(request["properties"]["email"]["maxLength"], 254);
        assert_eq!(request["properties"]["password"]["minLength"], 15);
        assert_eq!(request["properties"]["password"]["maxLength"], 128);
    }
}

fn assert_operation(
    document: &Value,
    path: &str,
    method: &str,
    success: &str,
    errors: &[&str],
    protected: bool,
) {
    let operation = &document["paths"][path][method];
    assert!(
        operation["responses"][success].is_object(),
        "{method} {path}"
    );
    for status in errors {
        assert_eq!(
            operation["responses"][status]["content"]["application/problem+json"]["schema"]["$ref"],
            "#/components/schemas/Problem",
            "{method} {path} {status}"
        );
    }
    let security = if protected {
        json!([{"bearer": []}])
    } else {
        json!(null)
    };
    assert_eq!(operation["security"], security, "{method} {path}");
}

#[sqlx::test(migrations = false)]
async fn openapi_documents_events(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;

    let document = support::json(app.get("/api-docs/openapi.json").await).await;

    let bearer = &document["components"]["securitySchemes"]["bearer"];
    assert_eq!(bearer["type"], "http");
    assert_eq!(bearer["scheme"], "bearer");
    let (list, one) = ("/api/v1/events", "/api/v1/events/{id}");
    for (path, method, success, errors, protected) in [
        (list, "get", "200", &["400", "503"][..], false),
        (list, "post", "201", &["400", "401", "403", "503"], true),
        (one, "get", "200", &["400", "404", "503"], false),
        (
            one,
            "patch",
            "200",
            &["400", "401", "403", "404", "503"],
            true,
        ),
        (
            one,
            "delete",
            "204",
            &["400", "401", "403", "404", "409", "503"],
            true,
        ),
    ] {
        assert_operation(&document, path, method, success, errors, protected);
    }
    let limit = &document["paths"][list]["get"]["parameters"][0];
    assert_eq!(limit["name"], "limit");
    assert_eq!(limit["schema"]["minimum"], 1);
    assert_eq!(limit["schema"]["maximum"], 100);
    assert_eq!(limit["schema"]["default"], 20);

    let schemas = &document["components"]["schemas"];
    let (create, update) = (
        &schemas["CreateEventRequest"],
        &schemas["UpdateEventRequest"],
    );
    assert_eq!(create["required"], json!(["name", "latitude", "longitude"]));
    assert_eq!(update["required"], json!(null));
    assert!(update["description"].as_str().unwrap().contains("null"));
    for request in [create, update] {
        let properties = &request["properties"];
        for field in ["description", "location_name"] {
            let pattern =
                regex::Regex::new(properties[field]["pattern"].as_str().unwrap()).unwrap();
            assert!(pattern.is_match(""));
            assert!(pattern.is_match("湖畔\nキャンプ場"));
            assert!(!pattern.is_match("湖畔\0キャンプ場"));
        }
        let name = &properties["name"];
        assert!(name.get("maxLength").is_none());
        let pattern = regex::Regex::new(name["pattern"].as_str().unwrap()).unwrap();
        for (input, valid) in [
            ("", false),
            (" \t\u{3000}", false),
            ("\u{85}", false),
            ("\u{feff}", true),
            (" \u{85}祭\n", true),
            (&format!(" {}　", "🏕".repeat(100)), true),
            (&format!(" {}　", "あ".repeat(101)), false),
            (&format!("{} {}", "あ".repeat(50), "い".repeat(50)), false),
            ("a\0b", false),
        ] {
            assert_eq!(pattern.is_match(input), valid, "{input:?}");
        }
        for (field, rules) in [
            ("name", json!({"type": "string", "minLength": 1})),
            ("description", json!({"type": "string", "maxLength": 2000})),
            (
                "location_name",
                json!({"type": ["string", "null"], "maxLength": 200}),
            ),
            (
                "latitude",
                json!({"type": "number", "minimum": -90, "maximum": 90}),
            ),
            (
                "longitude",
                json!({"type": "number", "minimum": -180, "maximum": 180}),
            ),
            (
                "max_precipitation_probability",
                json!({"type": ["integer", "null"], "minimum": 0, "maximum": 100}),
            ),
            (
                "max_wind_speed_mps",
                json!({"type": ["number", "null"], "exclusiveMinimum": 0, "maximum": 100}),
            ),
        ] {
            for (rule, expected) in rules.as_object().unwrap() {
                assert_eq!(&properties[field][rule], expected, "{field} {rule}");
            }
        }
    }
}

#[sqlx::test(migrations = false)]
async fn openapi_documents_event_slots(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;

    let document = support::json(app.get("/api-docs/openapi.json").await).await;

    let (list, one) = ("/api/v1/events/{id}/slots", "/api/v1/slots/{id}");
    let change_errors = ["400", "401", "403", "404", "409", "503"];
    for (path, method, success, errors, protected) in [
        (list, "get", "200", &["400", "404", "503"][..], false),
        (
            list,
            "post",
            "201",
            &["400", "401", "403", "404", "503"],
            true,
        ),
        (one, "get", "200", &["400", "404", "503"], false),
        (one, "patch", "200", &change_errors, true),
        (one, "delete", "204", &change_errors, true),
    ] {
        assert_operation(&document, path, method, success, errors, protected);
    }
    let parameters = document["paths"][list]["get"]["parameters"]
        .as_array()
        .unwrap();
    let names: Vec<_> = parameters.iter().map(|each| &each["name"]).collect();
    assert_eq!(names, ["id", "limit", "cursor"]);
    assert_eq!(parameters[1]["schema"]["minimum"], 1);
    assert_eq!(parameters[1]["schema"]["maximum"], 100);
    assert_eq!(parameters[1]["schema"]["default"], 20);

    let schemas = &document["components"]["schemas"];
    let (create, update) = (
        &schemas["CreateEventSlotRequest"],
        &schemas["UpdateEventSlotRequest"],
    );
    assert_eq!(
        create["required"],
        json!(["starts_at", "ends_at", "capacity"])
    );
    assert_eq!(update["required"], json!(null));
    for request in [create, update] {
        let properties = &request["properties"];
        for field in ["starts_at", "ends_at"] {
            assert_eq!(properties[field]["type"], "string", "{field}");
            assert_eq!(properties[field]["format"], "date-time", "{field}");
        }
        assert_eq!(properties["capacity"]["type"], "integer");
        assert_eq!(properties["capacity"]["minimum"], 1);
        assert_eq!(properties["capacity"]["maximum"], 10000);
    }
    let response = &schemas["EventSlotResponse"];
    assert_eq!(
        response["required"],
        json!([
            "id",
            "event_id",
            "starts_at",
            "ends_at",
            "capacity",
            "available",
            "cancelled_at"
        ])
    );
    assert_eq!(
        response["properties"]["cancelled_at"]["type"],
        json!(["string", "null"])
    );
}
