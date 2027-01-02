use crate::infrastructure::database::MigratedDatabase;

#[derive(Clone)]
pub struct HealthCheck {
    database: MigratedDatabase,
}

pub struct DatabaseUnavailable;

impl HealthCheck {
    pub fn new(database: MigratedDatabase) -> Self {
        Self { database }
    }

    pub async fn run(&self) -> Result<(), DatabaseUnavailable> {
        self.database.ping().await.map_err(|error| {
            tracing::error!(%error, "database is unavailable");
            DatabaseUnavailable
        })
    }
}
