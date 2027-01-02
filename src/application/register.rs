use uuid::Uuid;

use crate::application::check_health::DatabaseUnavailable;
use crate::domain::user::{Email, Name, Password, Role, User, UserId};
use crate::infrastructure::database::MigratedDatabase;
use crate::infrastructure::password;

#[derive(Clone)]
pub struct Register {
    database: MigratedDatabase,
}

pub enum RegisterError {
    EmailTaken,
    Database(DatabaseUnavailable),
}

impl Register {
    pub fn new(database: MigratedDatabase) -> Self {
        Self { database }
    }

    pub async fn run(
        &self,
        name: Name,
        email: Email,
        password: Password,
        role: Role,
    ) -> Result<User, RegisterError> {
        let user = User {
            id: UserId(Uuid::now_v7()),
            name,
            email,
            role,
        };
        let password_hash = password::hash(password).await;
        let inserted = self
            .database
            .insert_user_unless_email_taken(&user, &password_hash)
            .await
            .map_err(|error| RegisterError::Database(error.into()))?;
        if inserted {
            Ok(user)
        } else {
            Err(RegisterError::EmailTaken)
        }
    }
}
