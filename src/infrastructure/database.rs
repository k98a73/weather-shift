pub mod audit_logs;
mod event_slots;
mod events;
mod users;

use std::time::Duration;

use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Postgres};
use time::OffsetDateTime;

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

    pub async fn begin(&self) -> Result<Transaction, sqlx::Error> {
        self.0.begin().await.map(Transaction)
    }
}

pub struct Transaction(sqlx::Transaction<'static, Postgres>);

impl Transaction {
    /// `now()` はトランザクションの開始時刻のため、ロック待ちを反映しない。
    pub async fn clock_timestamp(&mut self) -> Result<OffsetDateTime, sqlx::Error> {
        sqlx::query_scalar("SELECT clock_timestamp()")
            .fetch_one(&mut *self.0)
            .await
    }

    pub async fn commit(self) -> Result<(), sqlx::Error> {
        self.0.commit().await
    }
}

async fn migrate_tolerating_newer_revisions(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::migrate!().set_ignore_missing(true).run(pool).await?;
    Ok(())
}
