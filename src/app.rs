use axum::Router;

use crate::application::check_health::HealthCheck;
use crate::application::login::Login;
use crate::application::register::Register;
use crate::config::JwtSecret;
use crate::infrastructure::database::MigratedDatabase;
use crate::infrastructure::jwt::Jwt;
use crate::presentation;

/// DB に接続してマイグレーションを終えてから、ルーターを組み立てる。
///
/// # Errors
///
/// DB に接続できない場合と、マイグレーションに失敗した場合。
pub async fn build(
    database_url: &str,
    jwt_secret: &JwtSecret,
    demo_mode: bool,
) -> Result<Router, sqlx::Error> {
    let database = MigratedDatabase::open(database_url).await?;
    Ok(presentation::router(
        demo_mode,
        HealthCheck::new(database.clone()),
        Register::new(database.clone()),
        Login::new(database, Jwt::new(jwt_secret)),
    ))
}
