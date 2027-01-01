use std::time::Duration;

use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

const ACQUIRE_TIMEOUT: Duration = Duration::from_secs(3);

/// マイグレーションを終えた DB への接続プール。
#[derive(Clone)]
pub struct Database(PgPool);

impl Database {
    pub async fn open(url: &str) -> Result<Self, sqlx::Error> {
        let pool = PgPoolOptions::new()
            .acquire_timeout(ACQUIRE_TIMEOUT)
            .connect(url)
            .await?;
        // 新しい版のマイグレーションを適用した後でも、旧版に戻して起動できるようにする
        // （docs/infrastructure/operations.md のデプロイ手順）。
        sqlx::migrate!().set_ignore_missing(true).run(&pool).await?;
        Ok(Self(pool))
    }

    /// プールは接続を渡す前に DB との疎通を確かめるため、取得できれば疎通している。
    /// 別にクエリを送ると、その応答待ちには `ACQUIRE_TIMEOUT` が効かない。
    pub async fn ping(&self) -> Result<(), sqlx::Error> {
        self.0.acquire().await.map(drop)
    }
}
