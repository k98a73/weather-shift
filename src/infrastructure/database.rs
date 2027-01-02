mod users;

use std::time::Duration;

use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

const ACQUIRE_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Clone)]
pub struct MigratedDatabase(PgPool);

impl MigratedDatabase {
    pub async fn open(url: &str) -> Result<Self, sqlx::Error> {
        let pool = PgPoolOptions::new()
            .acquire_timeout(ACQUIRE_TIMEOUT)
            .connect(url)
            .await?;
        migrate_tolerating_newer_revisions(&pool).await?;
        Ok(Self(pool))
    }

    /// プールは接続を渡す前に DB との疎通を確かめるため、取得できれば疎通している。
    /// 別にクエリを送ると、その応答待ちには `ACQUIRE_TIMEOUT` が効かない。
    pub async fn ping(&self) -> Result<(), sqlx::Error> {
        self.0.acquire().await.map(drop)
    }
}

async fn migrate_tolerating_newer_revisions(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::migrate!().set_ignore_missing(true).run(pool).await?;
    Ok(())
}
