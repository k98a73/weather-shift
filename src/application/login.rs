use crate::application::check_health::DatabaseUnavailable;
use crate::domain::user::{Email, Password};
use crate::infrastructure::database::MigratedDatabase;
use crate::infrastructure::jwt::Jwt;
use crate::infrastructure::password;

pub const TOKEN_LIFETIME_SECONDS: u64 = 60 * 60;

#[derive(Clone)]
pub struct Login {
    database: MigratedDatabase,
    tokens: Jwt,
}

pub enum LoginError {
    InvalidCredentials,
    Database(DatabaseUnavailable),
}

impl Login {
    pub fn new(database: MigratedDatabase, tokens: Jwt) -> Self {
        Self { database, tokens }
    }

    /// アクセストークンを返す。
    pub async fn run(&self, email: &Email, password: Password) -> Result<String, LoginError> {
        let account = self
            .database
            .find_account(email)
            .await
            .map_err(|error| LoginError::Database(error.into()))?;
        let hash = account
            .as_ref()
            .map(|account| account.password_hash.clone());
        let matches = password::verify(password, hash).await;
        match account {
            Some(account) if matches => {
                Ok(self
                    .tokens
                    .issue(account.id, account.role, TOKEN_LIFETIME_SECONDS))
            }
            _ => Err(LoginError::InvalidCredentials),
        }
    }
}
