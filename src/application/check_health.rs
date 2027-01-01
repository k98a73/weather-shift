use crate::infrastructure::database::Database;

#[derive(Clone)]
pub struct HealthCheck {
    database: Database,
}

/// DB に接続できない。
pub struct Unavailable;

impl HealthCheck {
    pub fn new(database: Database) -> Self {
        Self { database }
    }

    pub async fn run(&self) -> Result<(), Unavailable> {
        self.database.ping().await.map_err(|error| {
            tracing::error!(%error, "database is unavailable");
            Unavailable
        })
    }
}
