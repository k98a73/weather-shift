use std::io;
use std::net::SocketAddr;

use axum::Router;
use reqwest::header::CONTENT_TYPE;
use reqwest::{Method, RequestBuilder, Response};
use serde_json::Value;
use sqlx::postgres::PgConnectOptions;
use sqlx::{AssertSqlSafe, ConnectOptions};
use tokio::net::TcpListener;
use tokio::task::JoinSet;
use weather_shift::app;
use weather_shift::config::JwtSecret;

pub const SHORTEST_JWT_SECRET: &str = "test-only-jwt-secret-of-32-bytes";

pub fn jwt_secret() -> JwtSecret {
    JwtSecret::parse(SHORTEST_JWT_SECRET.to_owned()).unwrap()
}

pub struct TestApp {
    address: SocketAddr,
    _stops_on_drop: JoinSet<io::Result<()>>,
}

impl TestApp {
    pub async fn start(database: &PgConnectOptions) -> Self {
        Self::start_with(database, Router::new()).await
    }

    pub async fn start_with(database: &PgConnectOptions, test_routes: Router) -> Self {
        Self::start_in_mode(database, test_routes, false).await
    }

    pub async fn start_in_mode(
        database: &PgConnectOptions,
        test_routes: Router,
        demo_mode: bool,
    ) -> Self {
        let router = app::build(database.to_url_lossy().as_str(), &jwt_secret(), demo_mode)
            .await
            .unwrap()
            .merge(test_routes);
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let mut server = JoinSet::new();
        server.spawn(async move { axum::serve(listener, router).await });
        Self {
            address,
            _stops_on_drop: server,
        }
    }

    pub fn builder(&self, method: Method, path: &str) -> RequestBuilder {
        reqwest::Client::new().request(method, format!("http://{}{path}", self.address))
    }

    pub async fn request(&self, method: Method, path: &str) -> Response {
        self.builder(method, path).send().await.unwrap()
    }

    pub async fn post(&self, path: &str, body: &Value) -> Response {
        self.builder(Method::POST, path)
            .header(CONTENT_TYPE, "application/json")
            .body(body.to_string())
            .send()
            .await
            .unwrap()
    }

    pub async fn get(&self, path: &str) -> Response {
        self.request(Method::GET, path).await
    }
}

pub async fn drop_database(database: &PgConnectOptions) {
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
}

pub async fn json(response: Response) -> Value {
    serde_json::from_slice(&response.bytes().await.unwrap()).unwrap()
}

pub async fn assert_problem(response: Response, status: u16, title: &str, code: &str) {
    assert_eq!(response.status(), status);
    assert_eq!(
        response.headers()["content-type"],
        "application/problem+json"
    );
    let mut body = json(response).await;
    let detail = body.as_object_mut().unwrap().remove("detail").unwrap();
    assert_ne!(detail.as_str().unwrap(), "");
    assert_eq!(
        body,
        serde_json::json!({"type": "about:blank", "title": title, "status": status, "code": code})
    );
}
