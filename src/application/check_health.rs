use crate::infrastructure::database::MigratedDatabase;

#[derive(Clone)]
pub struct HealthCheck {
    database: MigratedDatabase,
}

pub struct DatabaseUnavailable;

/// 原因は応答に含めず、ここでログに残す。
impl From<sqlx::Error> for DatabaseUnavailable {
    fn from(error: sqlx::Error) -> Self {
        tracing::error!(%error, "database is unavailable");
        Self
    }
}

impl HealthCheck {
    pub fn new(database: MigratedDatabase) -> Self {
        Self { database }
    }

    pub async fn run(&self) -> Result<(), DatabaseUnavailable> {
        Ok(self.database.ping().await?)
    }
}
