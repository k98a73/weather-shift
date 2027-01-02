use std::time::Duration;

use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use reqwest::{Method, Response};
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{ConnectOptions, Connection, PgConnection};

use crate::auth::sign_up_as;
use crate::support::{self, TestApp, assert_problem, drop_database};

const EVENTS: &str = "/api/v1/events";
const MISSING: &str = "/api/v1/events/01946b1e-7c00-7000-8000-000000000001";

pub fn minimal() -> Value {
    json!({"name": "週末キャンプ", "latitude": 35.5, "longitude": 138.75})
}

fn full() -> Value {
    json!({
        "name": "週末キャンプ",
        "description": "焚き火を囲む",
        "latitude": 35.5,
        "longitude": 138.75,
        "location_name": "ふもとの広場",
        "max_precipitation_probability": 50,
        "max_wind_speed_mps": 10.5,
    })
}

pub fn with(mut body: Value, key: &str, value: &Value) -> Value {
    body[key] = value.clone();
    body
}

pub async fn send(
    app: &TestApp,
    method: Method,
    path: &str,
    token: &str,
    body: Option<&Value>,
) -> Response {
    let mut request = app
        .builder(method, path)
        .header(AUTHORIZATION, format!("Bearer {token}"));
    if let Some(body) = body {
        request = request
            .header(CONTENT_TYPE, "application/json")
            .body(body.to_string());
    }
    request.send().await.unwrap()
}

async fn post(app: &TestApp, token: &str, body: &Value) -> Response {
    send(app, Method::POST, EVENTS, token, Some(body)).await
}

pub async fn patch(app: &TestApp, path: &str, token: &str, body: &Value) -> Response {
    send(app, Method::PATCH, path, token, Some(body)).await
}

pub async fn delete(app: &TestApp, path: &str, token: &str) -> Response {
    send(app, Method::DELETE, path, token, None).await
}

pub async fn organizer(app: &TestApp) -> (String, String) {
    sign_up_as(app, "organizer@example.com", "organizer").await
}

pub async fn create(app: &TestApp, token: &str, body: &Value) -> Value {
    let response = post(app, token, body).await;
    assert_eq!(response.status(), 201);
    support::json(response).await
}

pub fn path_of(event: &Value) -> String {
    format!("{EVENTS}/{}", event["id"].as_str().unwrap())
}

pub async fn read(app: &TestApp, path: &str) -> Value {
    let response = app.get(path).await;
    assert_eq!(response.status(), 200);
    support::json(response).await
}

pub async fn assert_invalid_request(response: Response) {
    assert_problem(response, 400, "Bad Request", "invalid_request").await;
}

pub async fn assert_forbidden(response: Response) {
    assert_problem(response, 403, "Forbidden", "forbidden").await;
}

pub async fn assert_not_found(response: Response) {
    assert_problem(response, 404, "Not Found", "not_found").await;
}

pub async fn assert_unavailable(response: Response) {
    assert_problem(response, 503, "Service Unavailable", "unavailable").await;
}

pub async fn operations(connection: &mut PgConnection) -> Vec<(String, String, String, String)> {
    sqlx::query_as(
        "SELECT actor_id::text, action, target_type, target_id::text FROM audit_logs ORDER BY id",
    )
    .fetch_all(connection)
    .await
    .unwrap()
}

#[sqlx::test(migrations = false)]
async fn organizers_create_events_that_anyone_can_read(
    _: PgPoolOptions,
    database: PgConnectOptions,
) {
    let app = TestApp::start(&database).await;
    let (organizer_id, token) = organizer(&app).await;

    let request = with(full(), "name", &json!(" 週末キャンプ "));
    let created = create(&app, &token, &request).await;

    let id = created["id"].clone();
    assert_eq!(id.as_str().unwrap().as_bytes()[14], b'7');
    let expected = with(
        with(full(), "id", &id),
        "organizer_id",
        &organizer_id.clone().into(),
    );
    assert_eq!(created, expected);
    assert_eq!(read(&app, &path_of(&created)).await, expected);

    let created = create(&app, &token, &minimal()).await;
    let expected = json!({
        "id": created["id"],
        "organizer_id": organizer_id,
        "name": "週末キャンプ",
        "description": "",
        "latitude": 35.5,
        "longitude": 138.75,
        "location_name": null,
        "max_precipitation_probability": null,
        "max_wind_speed_mps": null,
    });
    assert_eq!(created, expected);
    assert_eq!(read(&app, &path_of(&created)).await, expected);
}

#[sqlx::test(migrations = false)]
async fn only_organizers_can_write(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let (_, participant) = sign_up_as(&app, "participant@example.com", "participant").await;
    let event = create(&app, &token, &full()).await;
    let path = path_of(&event);

    for (method, path) in [
        (Method::POST, EVENTS),
        (Method::PATCH, &path),
        (Method::DELETE, &path),
        (Method::PATCH, MISSING),
        (Method::DELETE, MISSING),
    ] {
        let anonymous = app.request(method.clone(), path).await;
        assert_eq!(anonymous.headers()["www-authenticate"], "Bearer");
        assert_problem(anonymous, 401, "Unauthorized", "unauthorized").await;
        let body = (method != Method::DELETE).then(minimal);
        assert_forbidden(send(&app, method, path, &participant, body.as_ref()).await).await;
    }

    assert_eq!(
        read(&app, EVENTS).await,
        json!({"items": [event], "next_cursor": null})
    );
}

#[sqlx::test(migrations = false)]
async fn only_the_owner_can_change_an_event(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, owner) = organizer(&app).await;
    let (_, other) = sign_up_as(&app, "other@example.com", "organizer").await;
    let event = create(&app, &owner, &full()).await;
    let path = path_of(&event);
    let change = json!({"name": "乗っ取り"});

    assert_forbidden(patch(&app, &path, &other, &change).await).await;
    assert_forbidden(delete(&app, &path, &other).await).await;
    assert_eq!(read(&app, &path).await, event);

    assert_not_found(app.get(MISSING).await).await;
    assert_not_found(patch(&app, MISSING, &other, &change).await).await;
    assert_not_found(delete(&app, MISSING, &other).await).await;
}

#[sqlx::test(migrations = false)]
async fn update_changes_only_the_given_fields(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let mut expected = create(&app, &token, &full()).await;
    let path = path_of(&expected);

    for (field, value) in [
        ("name", json!("平日キャンプ")),
        ("description", json!("")),
        ("latitude", json!(-90)),
        ("longitude", json!(180.0)),
        ("location_name", json!("湖畔")),
        ("max_precipitation_probability", json!(0)),
        ("max_wind_speed_mps", json!(100.0)),
        ("location_name", json!(null)),
        ("max_precipitation_probability", json!(null)),
        ("max_wind_speed_mps", json!(null)),
    ] {
        let response = patch(&app, &path, &token, &json!({field: value})).await;
        assert_eq!(response.status(), 200, "{field}");
        expected[field] = if field == "latitude" {
            json!(-90.0)
        } else {
            value
        };
        assert_eq!(support::json(response).await, expected, "{field}");
        assert_eq!(read(&app, &path).await, expected, "{field}");
    }

    let response = patch(&app, &path, &token, &json!({})).await;
    assert_eq!(response.status(), 200);
    assert_eq!(support::json(response).await, expected);
}

#[sqlx::test(migrations = false)]
async fn deleted_events_disappear(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let deleted = create(&app, &token, &full()).await;
    let kept = create(&app, &token, &minimal()).await;
    let path = path_of(&deleted);

    let response = delete(&app, &path, &token).await;

    assert_eq!(response.status(), 204);
    assert_eq!(response.bytes().await.unwrap(), "");
    assert_not_found(app.get(&path).await).await;
    assert_not_found(patch(&app, &path, &token, &json!({})).await).await;
    assert_not_found(delete(&app, &path, &token).await).await;
    assert_eq!(
        read(&app, EVENTS).await,
        json!({"items": [kept], "next_cursor": null})
    );
}

#[sqlx::test(migrations = false)]
async fn values_outside_the_rules_are_rejected(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let event = create(&app, &token, &full()).await;
    let path = path_of(&event);

    for (field, value) in [
        ("name", json!(" \u{3000}")),
        ("name", json!("あ".repeat(101))),
        ("name", json!(format!(" {}　", "あ".repeat(101)))),
        ("name", json!("a\0b")),
        ("name", json!(null)),
        ("name", json!(1)),
        ("description", json!("あ".repeat(2001))),
        ("description", json!("a\0b")),
        ("description", json!(null)),
        ("latitude", json!(90.1)),
        ("latitude", json!(-90.1)),
        ("latitude", json!("35.5")),
        ("latitude", json!(null)),
        ("longitude", json!(180.1)),
        ("longitude", json!(-180.1)),
        ("longitude", json!(null)),
        ("location_name", json!("あ".repeat(201))),
        ("location_name", json!("a\0b")),
        ("max_precipitation_probability", json!(-1)),
        ("max_precipitation_probability", json!(101)),
        ("max_precipitation_probability", json!(50.5)),
        ("max_wind_speed_mps", json!(0)),
        ("max_wind_speed_mps", json!(100.1)),
    ] {
        assert_invalid_request(post(&app, &token, &with(full(), field, &value)).await).await;
        assert_invalid_request(patch(&app, &path, &token, &json!({field: value})).await).await;
    }
    for field in ["name", "latitude", "longitude"] {
        let mut missing = full();
        missing.as_object_mut().unwrap().remove(field);
        assert_invalid_request(post(&app, &token, &missing).await).await;
    }
    for array in [json!([]), json!(["週末キャンプ", "", 35.5, 138.75])] {
        assert_invalid_request(post(&app, &token, &array).await).await;
        assert_invalid_request(patch(&app, &path, &token, &array).await).await;
    }

    assert_eq!(
        read(&app, EVENTS).await,
        json!({"items": [event], "next_cursor": null})
    );
}

#[sqlx::test(migrations = false)]
async fn event_names_are_trimmed_before_counting(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let event = create(&app, &token, &minimal()).await;
    for name in ["祭".to_owned(), "🏕".repeat(100)] {
        let padded = json!(format!(" \t{name}　"));
        let created = create(&app, &token, &with(minimal(), "name", &padded)).await;
        assert_eq!(created["name"], name);
        let updated = patch(&app, &path_of(&event), &token, &json!({"name": padded})).await;
        assert_eq!(updated.status(), 200);
        assert_eq!(support::json(updated).await["name"], name);
    }
}

#[sqlx::test(migrations = false)]
async fn values_on_the_limits_are_accepted(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;

    for (field, value) in [
        ("name", json!("あ".repeat(100))),
        ("description", json!("あ".repeat(2000))),
        ("latitude", json!(90.0)),
        ("longitude", json!(-180.0)),
        ("location_name", json!("あ".repeat(200))),
        ("max_precipitation_probability", json!(0)),
        ("max_precipitation_probability", json!(100)),
        ("max_wind_speed_mps", json!(0.1)),
        ("max_wind_speed_mps", json!(100.0)),
    ] {
        let created = create(&app, &token, &with(full(), field, &value)).await;
        assert_eq!(created[field], value);
    }
}

#[sqlx::test(migrations = false)]
async fn ids_that_are_not_uuids_are_rejected(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;

    for path in ["/api/v1/events/1", "/api/v1/events/%FF"] {
        assert_invalid_request(app.get(path).await).await;
        assert_invalid_request(patch(&app, path, &token, &json!({})).await).await;
        assert_invalid_request(delete(&app, path, &token).await).await;
    }
}

fn ids(page: &Value) -> Vec<String> {
    let items = page["items"].as_array().unwrap();
    items
        .iter()
        .map(|event| event["id"].as_str().unwrap().to_owned())
        .collect()
}

#[sqlx::test(migrations = false)]
async fn events_are_paged_in_id_order(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    assert_eq!(
        read(&app, EVENTS).await,
        json!({"items": [], "next_cursor": null})
    );
    let (organizer_id, _) = organizer(&app).await;
    let mut connection = database.connect().await.unwrap();
    let mut expected: Vec<String> = sqlx::query_scalar(
        "INSERT INTO events (id, organizer_id, name, latitude, longitude, created_at)
         SELECT gen_random_uuid(), $1::uuid, 'event', 0, 0, now() FROM generate_series(1, 120)
         RETURNING id::text",
    )
    .bind(organizer_id)
    .fetch_all(&mut connection)
    .await
    .unwrap();
    connection.close().await.unwrap();
    expected.sort();

    let first = read(&app, EVENTS).await;
    assert_eq!(ids(&first), expected[..20]);
    assert_eq!(first["next_cursor"], expected[19]);

    for limit in [40, 50, 100] {
        let mut path = format!("{EVENTS}?limit={limit}");
        let mut pages = expected.chunks(limit).peekable();
        while let Some(expected) = pages.next() {
            let page = read(&app, &path).await;
            assert_eq!(ids(&page), expected, "{path}");
            let next = pages.peek().and(expected.last());
            assert_eq!(page["next_cursor"], json!(next), "{path}");
            path = format!("{EVENTS}?limit={limit}&cursor={}", expected.last().unwrap());
        }
    }
}

#[sqlx::test(migrations = false)]
async fn invalid_paging_is_rejected(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;

    for query in [
        "limit=0",
        "limit=101",
        "limit=256",
        "limit=-1",
        "limit=abc",
        "limit=",
        "cursor=abc",
        "cursor=",
    ] {
        assert_invalid_request(app.get(&format!("{EVENTS}?{query}")).await).await;
    }
    assert_eq!(
        app.get(&format!("{EVENTS}?limit=1")).await.status(),
        200,
        "the smallest limit"
    );
}

#[sqlx::test(migrations = false)]
async fn successful_writes_are_recorded(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (owner_id, owner) = organizer(&app).await;
    let (_, other) = sign_up_as(&app, "other@example.com", "organizer").await;
    let event = create(&app, &owner, &full()).await;
    let path = path_of(&event);

    assert_forbidden(patch(&app, &path, &other, &json!({"name": "a"})).await).await;
    assert_forbidden(delete(&app, &path, &other).await).await;
    assert_invalid_request(patch(&app, &path, &owner, &json!({"name": ""})).await).await;
    assert_not_found(delete(&app, MISSING, &owner).await).await;
    let updated = patch(&app, &path, &owner, &json!({"name": "平日キャンプ"})).await;
    assert_eq!(updated.status(), 200);
    assert_eq!(delete(&app, &path, &owner).await.status(), 204);

    let mut connection = database.connect().await.unwrap();
    let recorded = operations(&mut connection).await;
    connection.close().await.unwrap();
    let id = event["id"].as_str().unwrap();
    assert_eq!(
        recorded,
        ["event.create", "event.update", "event.delete"].map(|action| (
            owner_id.clone(),
            action.to_owned(),
            "event".to_owned(),
            id.to_owned()
        ))
    );
}

#[sqlx::test(migrations = false)]
async fn nothing_changes_when_the_operation_cannot_be_recorded(
    _: PgPoolOptions,
    database: PgConnectOptions,
) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let event = create(&app, &token, &full()).await;
    let path = path_of(&event);
    let mut connection = database.connect().await.unwrap();
    sqlx::query("ALTER TABLE audit_logs RENAME TO unavailable")
        .execute(&mut connection)
        .await
        .unwrap();
    connection.close().await.unwrap();

    assert_unavailable(post(&app, &token, &minimal()).await).await;
    assert_unavailable(patch(&app, &path, &token, &json!({"name": "a"})).await).await;
    assert_unavailable(delete(&app, &path, &token).await).await;

    assert_eq!(
        read(&app, EVENTS).await,
        json!({"items": [event], "next_cursor": null})
    );
}

pub async fn wait_for_a_blocked_query(connection: &mut PgConnection) {
    for _ in 0..100 {
        let blocked: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT FROM pg_stat_activity
             WHERE datname = current_database() AND wait_event_type = 'Lock')",
        )
        .fetch_one(&mut *connection)
        .await
        .unwrap();
        if blocked {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("no query waited for the lock");
}

#[sqlx::test(migrations = false)]
async fn concurrent_changes_are_not_lost(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let event = create(&app, &token, &full()).await;
    let path = path_of(&event);
    let mut observer = database.connect().await.unwrap();

    for (sql, status) in [
        ("UPDATE events SET name = 'concurrent'", 200),
        ("DELETE FROM events", 404),
    ] {
        let mut concurrent = database.connect().await.unwrap();
        let mut transaction = concurrent.begin().await.unwrap();
        sqlx::query(sql).execute(&mut *transaction).await.unwrap();
        let change = json!({"description": "変更後"});

        let (response, ()) = tokio::join!(patch(&app, &path, &token, &change), async {
            wait_for_a_blocked_query(&mut observer).await;
            transaction.commit().await.unwrap();
        });

        assert_eq!(response.status(), status);
        if status == 200 {
            let expected = with(
                with(event.clone(), "name", &json!("concurrent")),
                "description",
                &json!("変更後"),
            );
            assert_eq!(support::json(response).await, expected);
            assert_eq!(read(&app, &path).await, expected);
        }
        concurrent.close().await.unwrap();
    }
    observer.close().await.unwrap();
}

#[sqlx::test(migrations = false)]
async fn returns_503_when_the_database_goes_away(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    drop_database(&database).await;

    assert_unavailable(app.get(EVENTS).await).await;
    assert_unavailable(app.get(MISSING).await).await;
    assert_unavailable(post(&app, &token, &minimal()).await).await;
    assert_unavailable(patch(&app, MISSING, &token, &json!({})).await).await;
    assert_unavailable(delete(&app, MISSING, &token).await).await;
}
