use std::io;
use std::net::SocketAddr;

use reqwest::{Method, Response};
use serde_json::Value;
use sqlx::postgres::PgConnectOptions;
use sqlx::{AssertSqlSafe, ConnectOptions};
use tokio::net::TcpListener;
use tokio::task::JoinSet;
use weather_shift::app;

pub struct TestApp {
    address: SocketAddr,
    _stops_on_drop: JoinSet<io::Result<()>>,
}

impl TestApp {
    pub async fn start(database: &PgConnectOptions) -> Self {
        let router = app::build(database.to_url_lossy().as_str()).await.unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let mut server = JoinSet::new();
        server.spawn(async move { axum::serve(listener, router).await });
        Self {
            address,
            _stops_on_drop: server,
        }
    }

    pub async fn request(&self, method: Method, path: &str) -> Response {
        reqwest::Client::new()
            .request(method, format!("http://{}{path}", self.address))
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
