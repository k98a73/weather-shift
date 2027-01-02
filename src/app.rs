use axum::Router;

use crate::application::check_health::HealthCheck;
use crate::infrastructure::database::MigratedDatabase;
use crate::presentation;

/// DB に接続してマイグレーションを終えてから、ルーターを組み立てる。
///
/// # Errors
///
/// DB に接続できない場合と、マイグレーションに失敗した場合。
pub async fn build(database_url: &str) -> Result<Router, sqlx::Error> {
    let database = MigratedDatabase::open(database_url).await?;
    Ok(presentation::router(HealthCheck::new(database)))
}
