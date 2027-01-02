use reqwest::{Method, Response};
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{AssertSqlSafe, ConnectOptions, Connection, PgConnection};

use crate::auth::sign_up_as;
use crate::events::{
    assert_forbidden, assert_invalid_request, assert_not_found, assert_unavailable, create, delete,
    minimal, operations, organizer, patch, path_of, read, send, wait_for_a_blocked_query, with,
};
use crate::support::{self, TestApp, assert_problem, drop_database};

const MISSING: &str = "/api/v1/slots/01946b1e-7c00-7000-8000-000000000001";
const SLOTS_OF_MISSING: &str = "/api/v1/events/01946b1e-7c00-7000-8000-000000000001/slots";

fn slot() -> Value {
    json!({
        "starts_at": "2100-01-01T01:00:00Z",
        "ends_at": "2100-01-01T03:30:00Z",
        "capacity": 20,
    })
}

fn slots_of(event: &Value) -> String {
    format!("{}/slots", path_of(event))
}

fn slot_path(id: &str) -> String {
    format!("/api/v1/slots/{id}")
}

fn id_of(value: &Value) -> &str {
    value["id"].as_str().unwrap()
}

async fn post(app: &TestApp, path: &str, token: &str, body: &Value) -> Response {
    send(app, Method::POST, path, token, Some(body)).await
}

async fn add(app: &TestApp, token: &str, event: &Value, body: &Value) -> Value {
    let response = post(app, &slots_of(event), token, body).await;
    assert_eq!(response.status(), 201);
    support::json(response).await
}

async fn assert_invalid_state(response: Response) {
    assert_problem(response, 409, "Conflict", "invalid_state").await;
}

async fn assert_slot_cancelled(response: Response) {
    assert_problem(response, 409, "Conflict", "slot_cancelled").await;
}

async fn execute(connection: &mut PgConnection, sql: &str) {
    sqlx::query(AssertSqlSafe(sql))
        .execute(connection)
        .await
        .unwrap();
}

async fn insert_starting_in(
    connection: &mut PgConnection,
    event: &Value,
    starts_in: &str,
    ends_in: &str,
) -> String {
    sqlx::query_scalar(
        "INSERT INTO event_slots
             (id, event_id, starts_at, ends_at, capacity, reserved_count, created_at)
         VALUES (gen_random_uuid(), $1::uuid, clock_timestamp() + $2::interval,
             clock_timestamp() + $3::interval, 10, 0, now())
         RETURNING id::text",
    )
    .bind(id_of(event))
    .bind(starts_in)
    .bind(ends_in)
    .fetch_one(connection)
    .await
    .unwrap()
}

#[sqlx::test(migrations = false)]
async fn organizers_add_slots_that_anyone_can_read(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let event = create(&app, &token, &minimal()).await;
    let empty = json!({"items": [], "next_cursor": null});
    assert_eq!(read(&app, &slots_of(&event)).await, empty);

    let request = with(slot(), "starts_at", &json!("2100-01-01T10:00:00+09:00"));
    let created = add(&app, &token, &event, &request).await;

    assert_eq!(id_of(&created).as_bytes()[14], b'7');
    let mut expected = json!({
        "id": created["id"],
        "event_id": event["id"],
        "starts_at": "2100-01-01T01:00:00Z",
        "ends_at": "2100-01-01T03:30:00Z",
        "capacity": 20,
        "available": 20,
        "cancelled_at": null,
    });
    assert_eq!(created, expected);
    let path = slot_path(id_of(&created));
    assert_eq!(read(&app, &path).await, expected);

    let mut connection = database.connect().await.unwrap();
    execute(
        &mut connection,
        "UPDATE event_slots SET reserved_count = 15, cancelled_at = '2099-12-31T00:00:00Z'",
    )
    .await;
    connection.close().await.unwrap();
    expected["available"] = json!(5);
    expected["cancelled_at"] = json!("2099-12-31T00:00:00Z");
    assert_eq!(read(&app, &path).await, expected);
    assert_eq!(
        read(&app, &slots_of(&event)).await,
        json!({"items": [expected], "next_cursor": null})
    );
}

#[sqlx::test(migrations = false)]
async fn only_the_owner_can_write(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, owner) = organizer(&app).await;
    let (_, other) = sign_up_as(&app, "other@example.com", "organizer").await;
    let (_, participant) = sign_up_as(&app, "participant@example.com", "participant").await;
    let event = create(&app, &owner, &minimal()).await;
    let created = add(&app, &owner, &event, &slot()).await;
    let (slots, path) = (slots_of(&event), slot_path(id_of(&created)));

    for (method, path, missing) in [
        (Method::POST, slots.as_str(), SLOTS_OF_MISSING),
        (Method::PATCH, &path, MISSING),
        (Method::DELETE, &path, MISSING),
    ] {
        let anonymous = app.request(method.clone(), path).await;
        assert_eq!(anonymous.headers()["www-authenticate"], "Bearer");
        assert_problem(anonymous, 401, "Unauthorized", "unauthorized").await;
        let body = (method != Method::DELETE).then(slot);
        for token in [&participant, &other] {
            let response = send(&app, method.clone(), path, token, body.as_ref()).await;
            assert_forbidden(response).await;
        }
        assert_not_found(send(&app, method, missing, &owner, body.as_ref()).await).await;
    }

    assert_eq!(
        read(&app, &slots).await,
        json!({"items": [created], "next_cursor": null})
    );
    assert_not_found(app.get(MISSING).await).await;
    assert_not_found(app.get(SLOTS_OF_MISSING).await).await;
}

#[sqlx::test(migrations = false)]
async fn values_outside_the_rules_are_rejected(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let event = create(&app, &token, &minimal()).await;
    let created = add(&app, &token, &event, &slot()).await;
    let (slots, path) = (slots_of(&event), slot_path(id_of(&created)));

    for (field, value) in [
        ("starts_at", json!("2020-01-01T01:00:00Z")),
        ("starts_at", json!("2100-01-01T03:30:00Z")),
        ("starts_at", json!("2099-12-25T03:29:59.999999Z")),
        ("starts_at", json!("2100-01-01T01:00:00")),
        ("starts_at", json!("2100-01-01")),
        ("starts_at", json!(4_102_448_400_i64)),
        ("starts_at", json!(null)),
        ("ends_at", json!("2100-01-01T01:00:00Z")),
        ("ends_at", json!("2100-01-08T01:00:00.000001Z")),
        ("ends_at", json!("9999-12-31T23:59:59-01:00")),
        ("ends_at", json!("")),
        ("ends_at", json!(null)),
        ("capacity", json!(0)),
        ("capacity", json!(-1)),
        ("capacity", json!(10_001)),
        ("capacity", json!(1.5)),
        ("capacity", json!("20")),
        ("capacity", json!(null)),
    ] {
        let response = post(&app, &slots, &token, &with(slot(), field, &value)).await;
        assert_eq!(response.status(), 400, "POST {field} {value}");
        assert_invalid_request(response).await;
        let response = patch(&app, &path, &token, &json!({field: value})).await;
        assert_eq!(response.status(), 400, "PATCH {field} {value}");
        assert_invalid_request(response).await;
    }
    let past = json!({"starts_at": "2020-01-01T00:00:00Z", "ends_at": "2020-01-02T00:00:00Z"});
    assert_invalid_request(patch(&app, &path, &token, &past).await).await;
    assert_invalid_request(post(&app, &slots, &token, &with(past, "capacity", &json!(20))).await)
        .await;
    let last_second = json!({
        "starts_at": "9999-12-31T22:00:00Z",
        "ends_at": "9999-12-31T23:59:59-01:00",
        "capacity": 20,
    });
    assert_invalid_request(post(&app, &slots, &token, &last_second).await).await;
    for field in ["starts_at", "ends_at", "capacity"] {
        let mut missing = slot();
        missing.as_object_mut().unwrap().remove(field);
        assert_invalid_request(post(&app, &slots, &token, &missing).await).await;
    }
    for array in [
        json!([]),
        json!(["2100-01-01T01:00:00Z", "2100-01-01T03:30:00Z", 20]),
    ] {
        assert_invalid_request(post(&app, &slots, &token, &array).await).await;
        assert_invalid_request(patch(&app, &path, &token, &array).await).await;
    }
    for path in ["/api/v1/slots/1", "/api/v1/slots/%FF"] {
        assert_invalid_request(app.get(path).await).await;
        assert_invalid_request(patch(&app, path, &token, &json!({})).await).await;
        assert_invalid_request(delete(&app, path, &token).await).await;
    }
    assert_invalid_request(app.get("/api/v1/events/1/slots").await).await;
    assert_invalid_request(post(&app, "/api/v1/events/1/slots", &token, &slot()).await).await;

    assert_eq!(
        read(&app, &slots).await,
        json!({"items": [created], "next_cursor": null})
    );
}

#[sqlx::test(migrations = false)]
async fn values_on_the_limits_are_accepted(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let event = create(&app, &token, &minimal()).await;

    for (field, value) in [
        ("capacity", json!(1)),
        ("capacity", json!(10_000)),
        ("ends_at", json!("2100-01-08T01:00:00Z")),
        ("ends_at", json!("2100-01-01T01:00:00.000001Z")),
    ] {
        let created = add(&app, &token, &event, &with(slot(), field, &value)).await;
        assert_eq!(created[field], value);
        assert_eq!(read(&app, &slot_path(id_of(&created))).await, created);
    }
}

#[sqlx::test(migrations = false)]
async fn timestamps_are_returned_as_they_are_stored(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let event = create(&app, &token, &minimal()).await;
    let request = json!({
        "starts_at": "2100-01-01T01:00:00.123456789Z",
        "ends_at": "2100-01-01T03:30:00.500Z",
        "capacity": 20,
    });

    let created = add(&app, &token, &event, &request).await;

    assert_eq!(created["starts_at"], "2100-01-01T01:00:00.123456Z");
    assert_eq!(created["ends_at"], "2100-01-01T03:30:00.5Z");
    assert_eq!(read(&app, &slot_path(id_of(&created))).await, created);
    let shorter_than_stored = json!({
        "starts_at": "2100-01-01T01:00:00.0000001Z",
        "ends_at": "2100-01-01T01:00:00.0000009Z",
        "capacity": 20,
    });
    assert_invalid_request(post(&app, &slots_of(&event), &token, &shorter_than_stored).await).await;
}

#[sqlx::test(migrations = false)]
async fn update_changes_only_the_given_fields(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let event = create(&app, &token, &minimal()).await;
    let mut expected = add(&app, &token, &event, &slot()).await;
    let path = slot_path(id_of(&expected));

    for change in [
        json!({"capacity": 5, "available": 999}),
        json!({"ends_at": "2100-01-01T02:00:00Z"}),
        json!({"starts_at": "2100-01-01T00:30:00Z"}),
        json!({"starts_at": "2100-02-01T00:00:00Z", "ends_at": "2100-02-08T00:00:00Z"}),
        json!({}),
    ] {
        let response = patch(&app, &path, &token, &change).await;
        assert_eq!(response.status(), 200, "{change}");
        for (field, value) in change.as_object().unwrap() {
            expected[field] = value.clone();
        }
        expected["available"] = expected["capacity"].clone();
        assert_eq!(support::json(response).await, expected, "{change}");
        assert_eq!(read(&app, &path).await, expected, "{change}");
    }
}

#[sqlx::test(migrations = false)]
async fn dates_of_ended_slots_cannot_change(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let event = create(&app, &token, &minimal()).await;
    let mut connection = database.connect().await.unwrap();
    let ended = insert_starting_in(&mut connection, &event, "-2 hours", "-1 second").await;
    let started = insert_starting_in(&mut connection, &event, "-2 hours", "1 hour").await;
    connection.close().await.unwrap();
    let (ended, started) = (slot_path(&ended), slot_path(&started));
    let before = read(&app, &ended).await;
    let dates = json!({"starts_at": "2100-01-01T00:00:00Z", "ends_at": "2100-01-02T00:00:00Z"});

    for change in [
        dates.clone(),
        json!({"ends_at": "2100-01-01T00:00:00Z"}),
        json!({"starts_at": "2020-01-01T00:00:00Z", "capacity": 5}),
    ] {
        assert_invalid_state(patch(&app, &ended, &token, &change).await).await;
    }
    assert_eq!(read(&app, &ended).await, before);

    let same_dates = json!({
        "starts_at": before["starts_at"],
        "ends_at": before["ends_at"],
        "capacity": 5,
    });
    for path in [&ended, &started] {
        let response = patch(&app, path, &token, &json!({"capacity": 30})).await;
        assert_eq!(response.status(), 200);
        assert_eq!(support::json(response).await["capacity"], 30);
    }
    let response = patch(&app, &ended, &token, &same_dates).await;
    assert_eq!(response.status(), 200);
    assert_eq!(support::json(response).await["capacity"], 5);

    let shorter = json!({"ends_at": read(&app, &started).await["starts_at"]});
    assert_invalid_request(patch(&app, &started, &token, &shorter).await).await;
    let response = patch(&app, &started, &token, &dates).await;
    assert_eq!(response.status(), 200, "the slot has not ended");
}

fn ids(page: &Value) -> Vec<String> {
    let items = page["items"].as_array().unwrap();
    items.iter().map(|slot| id_of(slot).to_owned()).collect()
}

#[sqlx::test(migrations = false)]
async fn listing_slots_during_event_deletion_returns_a_consistent_page(
    _: PgPoolOptions,
    database: PgConnectOptions,
) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let event = create(&app, &token, &minimal()).await;
    let created = add(&app, &token, &event, &slot()).await;
    let path = slots_of(&event);
    let mut observer = database.connect().await.unwrap();
    let mut connection = database.connect().await.unwrap();
    let mut deletion = connection.begin().await.unwrap();
    execute(
        &mut deletion,
        "LOCK TABLE event_slots IN ACCESS EXCLUSIVE MODE",
    )
    .await;
    execute(&mut deletion, "DELETE FROM event_slots").await;
    execute(&mut deletion, "DELETE FROM events").await;

    let (response, ()) = tokio::join!(app.get(&path), async {
        wait_for_a_blocked_query(&mut observer).await;
        deletion.commit().await.unwrap();
    });
    match response.status().as_u16() {
        200 => assert_eq!(
            support::json(response).await,
            json!({"items": [created], "next_cursor": null})
        ),
        _ => assert_not_found(response).await,
    }
    assert_not_found(app.get(&path).await).await;
    observer.close().await.unwrap();
    connection.close().await.unwrap();
}

#[sqlx::test(migrations = false)]
async fn slots_are_paged_by_start_time(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let event = create(&app, &token, &minimal()).await;
    let other = create(&app, &token, &minimal()).await;
    add(&app, &token, &other, &slot()).await;
    let mut connection = database.connect().await.unwrap();
    let mut slots: Vec<(i32, String)> = sqlx::query_as(
        "INSERT INTO event_slots
             (id, event_id, starts_at, ends_at, capacity, reserved_count, created_at)
         SELECT gen_random_uuid(), $1::uuid, start, start + interval '1 hour', n, 0, now()
         FROM generate_series(1, 120) n,
             LATERAL (SELECT timestamptz '2100-01-01' - (n / 3) * interval '1.000001 s' AS start) s
         RETURNING -(capacity / 3), id::text",
    )
    .bind(id_of(&event))
    .fetch_all(&mut connection)
    .await
    .unwrap();
    connection.close().await.unwrap();
    slots.sort();
    let expected: Vec<String> = slots.into_iter().map(|(_, id)| id).collect();

    let list = slots_of(&event);
    assert_eq!(ids(&read(&app, &list).await), expected[..20]);
    for limit in [7, 40, 100] {
        let mut path = format!("{list}?limit={limit}");
        let mut pages = expected.chunks(limit).peekable();
        while let Some(expected) = pages.next() {
            let page = read(&app, &path).await;
            assert_eq!(ids(&page), expected, "{path}");
            let Some(cursor) = page["next_cursor"].as_str() else {
                assert!(pages.peek().is_none(), "{path}");
                break;
            };
            assert!(pages.peek().is_some(), "{path}");
            path = format!("{list}?limit={limit}&cursor={cursor}");
        }
        assert!(pages.next().is_none(), "{path}");
    }
}

#[sqlx::test(migrations = false)]
async fn paging_continues_after_the_last_read_slot_is_deleted(
    _: PgPoolOptions,
    database: PgConnectOptions,
) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let event = create(&app, &token, &minimal()).await;
    let first = add(&app, &token, &event, &slot()).await;
    let second = add(&app, &token, &event, &slot()).await;
    let list = slots_of(&event);

    let page = read(&app, &format!("{list}?limit=1")).await;
    assert_eq!(page["items"], json!([first]));
    let response = delete(&app, &slot_path(id_of(&first)), &token).await;
    assert_eq!(response.status(), 204);

    let cursor = page["next_cursor"].as_str().unwrap();
    assert_eq!(
        read(&app, &format!("{list}?limit=1&cursor={cursor}")).await,
        json!({"items": [second], "next_cursor": null})
    );
}

#[sqlx::test(migrations = false)]
async fn invalid_paging_is_rejected(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let event = create(&app, &token, &minimal()).await;
    let list = slots_of(&event);

    for query in [
        "limit=0",
        "limit=101",
        "limit=abc",
        "cursor=",
        "cursor=abc",
        "cursor=01946b1e-7c00-7000-8000-000000000001",
        "cursor=2100-01-01T00:00:00Z",
        "cursor=2100-01-01T00:00:00Z_1",
        "cursor=2100-01-01_01946b1e-7c00-7000-8000-000000000001",
    ] {
        assert_invalid_request(app.get(&format!("{list}?{query}")).await).await;
    }
    for limit in [1, 100] {
        let response = app.get(&format!("{list}?limit={limit}")).await;
        assert_eq!(response.status(), 200, "{limit}");
    }
}

#[sqlx::test(migrations = false)]
async fn slots_can_be_deleted_unless_cancelled(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let event = create(&app, &token, &minimal()).await;
    let mut connection = database.connect().await.unwrap();
    let ended = insert_starting_in(&mut connection, &event, "-2 hours", "-1 hour").await;
    let cancelled = add(&app, &token, &event, &slot()).await;
    execute(
        &mut connection,
        "UPDATE event_slots SET cancelled_at = now() WHERE ends_at > now()",
    )
    .await;
    connection.close().await.unwrap();
    let upcoming = add(&app, &token, &event, &slot()).await;

    for id in [ended.as_str(), id_of(&upcoming)] {
        let path = slot_path(id);
        let response = delete(&app, &path, &token).await;
        assert_eq!(response.status(), 204);
        assert_eq!(response.bytes().await.unwrap(), "");
        assert_not_found(app.get(&path).await).await;
        assert_not_found(patch(&app, &path, &token, &json!({})).await).await;
        assert_not_found(delete(&app, &path, &token).await).await;
    }
    assert_slot_cancelled(delete(&app, &slot_path(id_of(&cancelled)), &token).await).await;

    assert_eq!(
        ids(&read(&app, &slots_of(&event)).await),
        [id_of(&cancelled)]
    );
}

#[sqlx::test(migrations = false)]
async fn deleting_an_event_deletes_its_slots_unless_one_is_cancelled(
    _: PgPoolOptions,
    database: PgConnectOptions,
) {
    let app = TestApp::start(&database).await;
    let (owner_id, token) = organizer(&app).await;
    let event = create(&app, &token, &minimal()).await;
    let other = create(&app, &token, &minimal()).await;
    let first = add(&app, &token, &event, &slot()).await;
    let second = add(&app, &token, &event, &slot()).await;
    let kept = add(&app, &token, &other, &slot()).await;
    let mut connection = database.connect().await.unwrap();
    let written = operations(&mut connection).await;

    let cancel = format!(
        "UPDATE event_slots SET cancelled_at = now() WHERE id = '{}'",
        id_of(&second)
    );
    execute(&mut connection, &cancel).await;
    assert_slot_cancelled(delete(&app, &path_of(&event), &token).await).await;
    assert_eq!(read(&app, &path_of(&event)).await, event);
    assert_eq!(
        ids(&read(&app, &slots_of(&event)).await),
        [id_of(&first), id_of(&second)]
    );
    assert_eq!(operations(&mut connection).await, written);

    execute(
        &mut connection,
        "UPDATE event_slots SET cancelled_at = NULL",
    )
    .await;
    assert_eq!(delete(&app, &path_of(&event), &token).await.status(), 204);
    for path in [
        path_of(&event),
        slots_of(&event),
        slot_path(id_of(&first)),
        slot_path(id_of(&second)),
    ] {
        assert_not_found(app.get(&path).await).await;
    }
    assert_eq!(
        read(&app, &slots_of(&other)).await,
        json!({"items": [kept], "next_cursor": null})
    );
    let deleted = operations(&mut connection).await.split_off(written.len());
    connection.close().await.unwrap();
    assert_eq!(
        deleted,
        [
            ("event_slot", &first),
            ("event_slot", &second),
            ("event", &event)
        ]
        .map(|(target, value)| (
            owner_id.clone(),
            format!("{target}.delete"),
            target.to_owned(),
            id_of(value).to_owned()
        ))
    );
}

#[sqlx::test(migrations = false)]
async fn successful_writes_are_recorded(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (owner_id, token) = organizer(&app).await;
    let (_, other) = sign_up_as(&app, "other@example.com", "organizer").await;
    let event = create(&app, &token, &minimal()).await;
    let created = add(&app, &token, &event, &slot()).await;
    let path = slot_path(id_of(&created));

    let invalid = json!({"capacity": 0});
    assert_invalid_request(post(&app, &slots_of(&event), &token, &invalid).await).await;
    assert_forbidden(patch(&app, &path, &other, &json!({"capacity": 1})).await).await;
    assert_invalid_request(patch(&app, &path, &token, &invalid).await).await;
    assert_forbidden(delete(&app, &path, &other).await).await;
    let updated = patch(&app, &path, &token, &json!({"capacity": 1})).await;
    assert_eq!(updated.status(), 200);
    assert_eq!(delete(&app, &path, &token).await.status(), 204);

    let mut connection = database.connect().await.unwrap();
    let recorded = operations(&mut connection).await;
    connection.close().await.unwrap();
    assert_eq!(
        recorded[1..],
        [
            "event_slot.create",
            "event_slot.update",
            "event_slot.delete"
        ]
        .map(|action| (
            owner_id.clone(),
            action.to_owned(),
            "event_slot".to_owned(),
            id_of(&created).to_owned()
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
    let event = create(&app, &token, &minimal()).await;
    let created = add(&app, &token, &event, &slot()).await;
    let (slots, path) = (slots_of(&event), slot_path(id_of(&created)));
    let mut connection = database.connect().await.unwrap();
    execute(
        &mut connection,
        "ALTER TABLE audit_logs RENAME TO unavailable",
    )
    .await;
    connection.close().await.unwrap();

    assert_unavailable(post(&app, &slots, &token, &slot()).await).await;
    assert_unavailable(patch(&app, &path, &token, &json!({"capacity": 1})).await).await;
    assert_unavailable(delete(&app, &path, &token).await).await;
    assert_unavailable(delete(&app, &path_of(&event), &token).await).await;

    assert_eq!(
        read(&app, &slots).await,
        json!({"items": [created], "next_cursor": null})
    );
}

async fn send_while_locked(
    database: &PgConnectOptions,
    holding: &str,
    before_commit: &str,
    request: impl Future<Output = Response>,
) -> Response {
    let mut observer = database.connect().await.unwrap();
    let mut holder = database.connect().await.unwrap();
    let mut transaction = holder.begin().await.unwrap();
    execute(&mut transaction, holding).await;
    let (response, ()) = tokio::join!(request, async {
        wait_for_a_blocked_query(&mut observer).await;
        execute(&mut transaction, before_commit).await;
        transaction.commit().await.unwrap();
    });
    holder.close().await.unwrap();
    observer.close().await.unwrap();
    response
}

#[sqlx::test(migrations = false)]
async fn slots_are_not_added_to_an_event_being_deleted(
    _: PgPoolOptions,
    database: PgConnectOptions,
) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let event = create(&app, &token, &minimal()).await;
    let slots = slots_of(&event);

    let response = send_while_locked(
        &database,
        "DELETE FROM events",
        "SELECT",
        post(&app, &slots, &token, &slot()),
    )
    .await;

    assert_not_found(response).await;
}

#[sqlx::test(migrations = false)]
async fn slots_being_added_are_deleted_with_the_event(
    _: PgPoolOptions,
    database: PgConnectOptions,
) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let event = create(&app, &token, &minimal()).await;
    let path = path_of(&event);
    let id = "01946b1e-7c00-7000-8000-000000000002";

    let response = send_while_locked(
        &database,
        "SELECT FROM events FOR NO KEY UPDATE",
        &format!(
            "INSERT INTO event_slots
                 (id, event_id, starts_at, ends_at, capacity, reserved_count, created_at)
             SELECT '{id}', id, '2100-01-01', '2100-01-02', 1, 0, now() FROM events"
        ),
        delete(&app, &path, &token),
    )
    .await;

    assert_eq!(response.status(), 204);
    assert_not_found(app.get(&path).await).await;
    assert_not_found(app.get(&slot_path(id)).await).await;
}

#[sqlx::test(migrations = false)]
async fn adding_slots_while_deleting_the_event_leaves_no_slot(
    _: PgPoolOptions,
    database: PgConnectOptions,
) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;

    for _ in 0..10 {
        let event = create(&app, &token, &minimal()).await;
        let (path, slots, body) = (path_of(&event), slots_of(&event), slot());
        let (first, deleted, second) = tokio::join!(
            post(&app, &slots, &token, &body),
            delete(&app, &path, &token),
            post(&app, &slots, &token, &body),
        );

        assert_eq!(deleted.status(), 204);
        for added in [first, second] {
            if added.status() == 201 {
                let added = support::json(added).await;
                assert_not_found(app.get(&slot_path(id_of(&added))).await).await;
            } else {
                assert_not_found(added).await;
            }
        }
    }
}

#[sqlx::test(migrations = false)]
async fn writes_to_a_slot_wait_for_the_event_and_the_slot(
    _: PgPoolOptions,
    database: PgConnectOptions,
) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;

    for lock in [
        "SELECT FROM events FOR NO KEY UPDATE",
        "SELECT FROM event_slots FOR UPDATE",
    ] {
        let event = create(&app, &token, &minimal()).await;
        let created = add(&app, &token, &event, &slot()).await;
        let path = slot_path(id_of(&created));
        let change = json!({"capacity": 8});

        let reserve = "UPDATE event_slots SET reserved_count = 5";
        let response = send_while_locked(
            &database,
            lock,
            reserve,
            patch(&app, &path, &token, &change),
        )
        .await;
        assert_eq!(response.status(), 200, "{lock}");
        let changed = support::json(response).await;
        assert_eq!(changed["available"], 3, "{lock}");
        assert_eq!(read(&app, &path).await, changed, "{lock}");

        let cancel = "UPDATE event_slots SET cancelled_at = now()";
        let response =
            send_while_locked(&database, lock, cancel, delete(&app, &path, &token)).await;
        assert_slot_cancelled(response).await;
        let response = delete(&app, &path_of(&event), &token).await;
        assert_slot_cancelled(response).await;

        let restore = "UPDATE event_slots SET cancelled_at = NULL";
        let response = send_while_locked(
            &database,
            lock,
            restore,
            delete(&app, &path_of(&event), &token),
        )
        .await;
        assert_eq!(response.status(), 204, "{lock}");
    }
}

#[sqlx::test(migrations = false)]
async fn deleting_an_event_locks_its_slots_in_id_order(
    _: PgPoolOptions,
    database: PgConnectOptions,
) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let event = create(&app, &token, &minimal()).await;
    let (first, second) = (
        "01946b1e-7c00-7000-8000-000000000001",
        "01946b1e-7c00-7000-8000-000000000002",
    );
    let mut connection = database.connect().await.unwrap();
    for (id, start) in [(second, "2100-01-01"), (first, "2100-01-02")] {
        let insert = format!(
            "INSERT INTO event_slots
                 (id, event_id, starts_at, ends_at, capacity, reserved_count, created_at)
             SELECT '{id}', id, '{start}', '2100-01-03', 1, 0, now() FROM events"
        );
        execute(&mut connection, &insert).await;
    }
    connection.close().await.unwrap();

    let response = send_while_locked(
        &database,
        &format!("SELECT FROM event_slots WHERE id = '{first}' FOR UPDATE"),
        &format!("SELECT FROM event_slots WHERE id = '{second}' FOR UPDATE NOWAIT"),
        delete(&app, &path_of(&event), &token),
    )
    .await;

    assert_eq!(response.status(), 204);
}

#[sqlx::test(migrations = false)]
async fn slots_deleted_during_a_change_are_not_found(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let event = create(&app, &token, &minimal()).await;

    for (lock, before_commit) in [
        ("DELETE FROM event_slots", "SELECT"),
        (
            "SELECT FROM events FOR UPDATE",
            "WITH slots AS (DELETE FROM event_slots) DELETE FROM events",
        ),
    ] {
        let created = add(&app, &token, &event, &slot()).await;
        let path = slot_path(id_of(&created));
        let response = send_while_locked(
            &database,
            lock,
            before_commit,
            patch(&app, &path, &token, &json!({"capacity": 1})),
        )
        .await;
        assert_not_found(response).await;
    }
}

#[sqlx::test(migrations = false)]
async fn time_is_judged_after_waiting_for_locks(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    let event = create(&app, &token, &minimal()).await;
    let mut connection = database.connect().await.unwrap();
    let wait_until = |time: &Value| format!("SELECT pg_sleep_until('{}')", time.as_str().unwrap());

    let starting = insert_starting_in(&mut connection, &event, "2 seconds", "1 hour").await;
    let starting = read(&app, &slot_path(&starting)).await;
    let body = json!({
        "starts_at": starting["starts_at"],
        "ends_at": starting["ends_at"],
        "capacity": 1,
    });
    let response = send_while_locked(
        &database,
        "SELECT FROM events FOR NO KEY UPDATE",
        &wait_until(&starting["starts_at"]),
        post(&app, &slots_of(&event), &token, &body),
    )
    .await;
    assert_invalid_request(response).await;

    let ending = insert_starting_in(&mut connection, &event, "-1 hour", "2 seconds").await;
    connection.close().await.unwrap();
    let path = slot_path(&ending);
    let ending = read(&app, &path).await;
    let response = send_while_locked(
        &database,
        "SELECT FROM event_slots FOR UPDATE",
        &wait_until(&ending["ends_at"]),
        patch(
            &app,
            &path,
            &token,
            &json!({"starts_at": "2100-01-01T00:00:00Z", "ends_at": "2100-01-02T00:00:00Z"}),
        ),
    )
    .await;
    assert_invalid_state(response).await;
}

#[sqlx::test(migrations = false)]
async fn returns_503_when_the_database_goes_away(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let (_, token) = organizer(&app).await;
    drop_database(&database).await;

    assert_unavailable(app.get(SLOTS_OF_MISSING).await).await;
    assert_unavailable(app.get(MISSING).await).await;
    assert_unavailable(post(&app, SLOTS_OF_MISSING, &token, &slot()).await).await;
    assert_unavailable(patch(&app, MISSING, &token, &json!({})).await).await;
    assert_unavailable(delete(&app, MISSING, &token).await).await;
}
