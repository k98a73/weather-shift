use axum::Router;
use axum::routing::get;
use jsonwebtoken::{
    Algorithm, DecodingKey, EncodingKey, Header, Validation, get_current_timestamp,
};
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use reqwest::{Method, Response};
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{ConnectOptions, Connection};
use weather_shift::{Authenticate, AuthenticatedUser, Organizer, Participant};

use crate::support::{
    self, SHORTEST_JWT_SECRET, TestApp, assert_problem, drop_database, jwt_secret,
};

const REGISTER: &str = "/api/v1/auth/register";
const LOGIN: &str = "/api/v1/auth/login";
const PASSWORD: &str = "correct horse battery staple";

fn user(email: &str, role: &str) -> Value {
    json!({"name": "山田太郎", "email": email, "password": PASSWORD, "role": role})
}

fn with(mut body: Value, key: &str, value: &str) -> Value {
    body[key] = value.into();
    body
}

async fn assert_invalid_request(response: Response) {
    assert_problem(response, 400, "Bad Request", "invalid_request").await;
}

async fn sign_up(app: &TestApp, role: &str) -> (String, String) {
    sign_up_as(app, &format!("{role}@example.com"), role).await
}

pub async fn sign_up_as(app: &TestApp, email: &str, role: &str) -> (String, String) {
    let registered = app.post(REGISTER, &user(email, role)).await;
    assert_eq!(registered.status(), 201);
    let id = support::json(registered).await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let session = app
        .post(LOGIN, &json!({"email": email, "password": PASSWORD}))
        .await;
    assert_eq!(session.status(), 200);
    let token = support::json(session).await["access_token"]
        .as_str()
        .unwrap()
        .to_owned();
    (id, token)
}

#[sqlx::test(migrations = false)]
async fn register_returns_the_user_and_stores_the_hash(
    _: PgPoolOptions,
    database: PgConnectOptions,
) {
    let app = TestApp::start(&database).await;
    let request = with(user("Taro@Example.COM", "organizer"), "name", " 山田太郎 ");

    let response = app.post(REGISTER, &request).await;

    assert_eq!(response.status(), 201);
    let mut body = support::json(response).await;
    let id = body.as_object_mut().unwrap().remove("id").unwrap();
    assert_eq!(
        body,
        json!({"name": "山田太郎", "email": "taro@example.com", "role": "organizer"})
    );
    let mut connection = database.connect().await.unwrap();
    let (stored_id, version, email, hash): (String, i32, String, String) = sqlx::query_as(
        "SELECT id::text, get_byte(uuid_send(id), 6) >> 4, email, password_hash FROM users",
    )
    .fetch_one(&mut connection)
    .await
    .unwrap();
    connection.close().await.unwrap();
    assert_eq!(id, stored_id);
    assert_eq!(version, 7);
    assert_eq!(email, "taro@example.com");
    assert!(hash.starts_with("$argon2id$"));
}

#[sqlx::test(migrations = false)]
async fn only_one_registration_succeeds_per_email(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;

    let (upper, lower) = (
        user("TARO@example.com", "participant"),
        user("taro@example.com", "organizer"),
    );
    let (first, second) = tokio::join!(app.post(REGISTER, &upper), app.post(REGISTER, &lower));

    let (created, rejected) = if first.status() == 201 {
        (first, second)
    } else {
        (second, first)
    };
    assert_eq!(created.status(), 201);
    assert_problem(rejected, 409, "Conflict", "email_taken").await;
    let later = app.post(REGISTER, &lower).await;
    assert_problem(later, 409, "Conflict", "email_taken").await;
}

#[sqlx::test(migrations = false)]
async fn register_accepts_passwords_of_15_to_128_characters(
    _: PgPoolOptions,
    database: PgConnectOptions,
) {
    let app = TestApp::start(&database).await;

    for length in [15, 128] {
        let email = format!("user{length}@example.com");
        let password = "あ".repeat(length);
        let request = with(user(&email, "organizer"), "password", &password);
        assert_eq!(app.post(REGISTER, &request).await.status(), 201);
        let credentials = json!({"email": email, "password": password});
        assert_eq!(app.post(LOGIN, &credentials).await.status(), 200);
    }
    for length in [14, 129] {
        let password = "あ".repeat(length);
        let request = with(user("taro@example.com", "organizer"), "password", &password);
        assert_invalid_request(app.post(REGISTER, &request).await).await;
        assert_invalid_request(app.post(LOGIN, &request).await).await;
    }
}

#[sqlx::test(migrations = false)]
async fn invalid_input_is_rejected(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let valid = user("taro@example.com", "organizer");

    for (key, value) in [
        ("name", " ".to_owned()),
        ("name", "あ".repeat(101)),
        ("name", "a\0b".to_owned()),
        ("email", "taro".to_owned()),
        (
            "email",
            format!("{}@{}.example", "a".repeat(64), ["b"; 92].join(".")),
        ),
        ("role", "admin".to_owned()),
    ] {
        let response = app.post(REGISTER, &with(valid.clone(), key, &value)).await;
        assert_invalid_request(response).await;
    }
    for path in [REGISTER, LOGIN] {
        for key in ["email", "password"] {
            let mut missing = valid.clone();
            missing.as_object_mut().unwrap().remove(key);
            assert_invalid_request(app.post(path, &missing).await).await;
        }
        let post = || app.builder(Method::POST, path);
        let json = "application/json";
        for request in [
            post(),
            post().header(CONTENT_TYPE, json).body("{"),
            post().body(valid.to_string()),
            post()
                .header(CONTENT_TYPE, "text/plain")
                .body(valid.to_string()),
            post()
                .header(CONTENT_TYPE, json)
                .body(" ".repeat(3 * 1024 * 1024)),
        ] {
            assert_invalid_request(request.send().await.unwrap()).await;
        }
    }
}

#[sqlx::test(migrations = false)]
async fn login_returns_a_one_hour_hs256_token(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let registered = app
        .post(REGISTER, &user("taro@example.com", "organizer"))
        .await;
    let id = support::json(registered).await["id"].clone();

    let before = get_current_timestamp();
    let response = app
        .post(
            LOGIN,
            &json!({"email": "TARO@example.com", "password": PASSWORD}),
        )
        .await;
    let after = get_current_timestamp();

    assert_eq!(response.status(), 200);
    let mut body = support::json(response).await;
    let token = body
        .as_object_mut()
        .unwrap()
        .remove("access_token")
        .unwrap();
    assert_eq!(body, json!({"token_type": "Bearer", "expires_in": 3600}));
    let mut claims = jsonwebtoken::decode::<Value>(
        token.as_str().unwrap(),
        &DecodingKey::from_secret(SHORTEST_JWT_SECRET.as_bytes()).unwrap(),
        &Validation::new(Algorithm::HS256),
    )
    .unwrap()
    .claims;
    let exp = claims.as_object_mut().unwrap().remove("exp").unwrap();
    assert!((before + 3600..=after + 3600).contains(&exp.as_u64().unwrap()));
    assert_eq!(claims, json!({"sub": id, "role": "organizer"}));
}

#[sqlx::test(migrations = false)]
async fn login_does_not_reveal_whether_the_email_is_registered(
    _: PgPoolOptions,
    database: PgConnectOptions,
) {
    let app = TestApp::start(&database).await;
    app.post(REGISTER, &user("taro@example.com", "organizer"))
        .await;

    let wrong_password = PASSWORD.to_uppercase();
    let wrong = app
        .post(
            LOGIN,
            &json!({"email": "taro@example.com", "password": wrong_password}),
        )
        .await;
    let unknown = app
        .post(
            LOGIN,
            &json!({"email": "hanako@example.com", "password": PASSWORD}),
        )
        .await;

    assert_eq!(wrong.status(), 401);
    assert_eq!(unknown.status(), 401);
    let wrong = support::json(wrong).await;
    assert_eq!(wrong["code"], "invalid_credentials");
    assert_eq!(support::json(unknown).await, wrong);
    let again = app
        .post(
            LOGIN,
            &json!({"email": "taro@example.com", "password": wrong_password}),
        )
        .await;
    assert_problem(again, 401, "Unauthorized", "invalid_credentials").await;
}

#[sqlx::test(migrations = false)]
async fn returns_503_when_the_database_goes_away(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    drop_database(&database).await;

    for path in [REGISTER, LOGIN] {
        let response = app.post(path, &user("taro@example.com", "organizer")).await;
        assert_problem(response, 503, "Service Unavailable", "unavailable").await;
    }
}

async fn start_with_protected_routes(database: &PgConnectOptions) -> TestApp {
    let routes = Router::new()
        .route(
            "/test/user",
            get(async |user: AuthenticatedUser| user.id.0.to_string()),
        )
        .route(
            "/test/organizer",
            get(async |Organizer(id): Organizer| id.0.to_string()),
        )
        .route(
            "/test/participant",
            get(async |Participant(id): Participant| id.0.to_string()),
        )
        .with_state(Authenticate::new(&jwt_secret()));
    TestApp::start_with(database, routes).await
}

async fn get_as(app: &TestApp, path: &str, authorization: &str) -> Response {
    app.builder(Method::GET, path)
        .header(AUTHORIZATION, authorization)
        .send()
        .await
        .unwrap()
}

#[sqlx::test(migrations = false)]
async fn endpoints_accept_only_the_required_role(_: PgPoolOptions, database: PgConnectOptions) {
    let app = start_with_protected_routes(&database).await;

    for (role, allowed, denied) in [
        ("organizer", "/test/organizer", "/test/participant"),
        ("participant", "/test/participant", "/test/organizer"),
    ] {
        let (id, token) = sign_up(&app, role).await;
        let authorization = format!("Bearer {token}");
        for path in ["/test/user", allowed] {
            let response = get_as(&app, path, &authorization).await;
            assert_eq!(response.status(), 200);
            assert_eq!(response.text().await.unwrap(), id);
        }
        let response = get_as(&app, denied, &authorization).await;
        assert_problem(response, 403, "Forbidden", "forbidden").await;
    }
}

fn token(algorithm: Algorithm, secret: &str, claims: &Value) -> String {
    let key = EncodingKey::from_secret(secret.as_bytes()).unwrap();
    jsonwebtoken::encode(&Header::new(algorithm), claims, &key).unwrap()
}

#[sqlx::test(migrations = false)]
async fn invalid_tokens_are_unauthorized(_: PgPoolOptions, database: PgConnectOptions) {
    let app = start_with_protected_routes(&database).await;
    let now = get_current_timestamp();
    let claims = |role: &str, exp: u64| json!({"sub": "01946b1e-7c00-7000-8000-000000000001", "role": role, "exp": exp});
    let valid = token(
        Algorithm::HS256,
        SHORTEST_JWT_SECRET,
        &claims("participant", now + 60),
    );
    let response = get_as(&app, "/test/user", &format!("bearer {valid}")).await;
    assert_eq!(response.status(), 200);

    let organizer = token(
        Algorithm::HS256,
        SHORTEST_JWT_SECRET,
        &claims("organizer", now + 60),
    );
    let (_, signature) = valid.rsplit_once('.').unwrap();
    let (signed, _) = organizer.rsplit_once('.').unwrap();
    let (_, payload) = signed.split_once('.').unwrap();
    let other_secret = SHORTEST_JWT_SECRET.to_uppercase();
    let invalid = [
        (
            "expired",
            token(
                Algorithm::HS256,
                SHORTEST_JWT_SECRET,
                &claims("organizer", now),
            ),
        ),
        ("tampered", format!("{signed}.{signature}")),
        (
            "other key",
            token(
                Algorithm::HS256,
                &other_secret,
                &claims("organizer", now + 60),
            ),
        ),
        (
            "other algorithm",
            token(
                Algorithm::HS512,
                SHORTEST_JWT_SECRET,
                &claims("organizer", now + 60),
            ),
        ),
        ("unsigned", format!("eyJhbGciOiJub25lIn0.{payload}.")),
        (
            "without exp",
            token(
                Algorithm::HS256,
                SHORTEST_JWT_SECRET,
                &json!({"sub": "01946b1e-7c00-7000-8000-000000000001", "role": "organizer"}),
            ),
        ),
        ("malformed", "token".to_owned()),
    ];

    for path in ["/test/user", "/test/organizer", "/test/participant"] {
        let response = app.get(path).await;
        assert_eq!(response.headers()["www-authenticate"], "Bearer");
        assert_problem(response, 401, "Unauthorized", "unauthorized").await;
        let response = get_as(&app, path, &format!("Basic {valid}")).await;
        assert_problem(response, 401, "Unauthorized", "unauthorized").await;
        for (reason, token) in &invalid {
            let response = get_as(&app, path, &format!("Bearer {token}")).await;
            assert_eq!(response.status(), 401, "{reason}");
            assert_eq!(response.headers()["www-authenticate"], "Bearer", "{reason}");
            assert_problem(response, 401, "Unauthorized", "unauthorized").await;
        }
    }
}

#[sqlx::test(migrations = false)]
async fn demo_rejects_registration_but_allows_login(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let email = "existing@example.com";
    assert_eq!(
        app.post(REGISTER, &user(email, "participant"))
            .await
            .status(),
        201
    );
    drop(app);

    let demo = TestApp::start_in_mode(&database, Router::new(), true).await;
    for role in ["organizer", "participant"] {
        let response = demo.post(REGISTER, &user("new@example.com", role)).await;
        assert_problem(response, 403, "Forbidden", "demo_restricted").await;
    }
    let mut connection = database.connect().await.unwrap();
    let emails: Vec<String> = sqlx::query_scalar("SELECT email FROM users")
        .fetch_all(&mut connection)
        .await
        .unwrap();
    connection.close().await.unwrap();
    assert_eq!(emails, [email]);
    let credentials = json!({"email": email, "password": PASSWORD});
    assert_eq!(demo.post(LOGIN, &credentials).await.status(), 200);
}

#[sqlx::test(migrations = false)]
async fn register_rejects_array(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    let email = "taro@example.com";
    let array = json!(["山田太郎", email, PASSWORD, "organizer"]);
    assert_invalid_request(app.post(REGISTER, &array).await).await;
    assert_eq!(
        app.post(REGISTER, &user(email, "organizer")).await.status(),
        201
    );
}

#[sqlx::test(migrations = false)]
async fn login_rejects_array(_: PgPoolOptions, database: PgConnectOptions) {
    let app = TestApp::start(&database).await;
    sign_up(&app, "organizer").await;
    let array = json!(["organizer@example.com", PASSWORD]);
    assert_invalid_request(app.post(LOGIN, &array).await).await;
}
