use uuid::Uuid;

use super::MigratedDatabase;
use crate::domain::user::{Email, Role, User, UserId};
use crate::infrastructure::password::PasswordHash;

pub struct Account {
    pub id: UserId,
    pub role: Role,
    pub password_hash: PasswordHash,
}

impl MigratedDatabase {
    /// 同じメールが登録済みなら、何も変えずに `false` を返す。
    pub async fn insert_user(
        &self,
        user: &User,
        password_hash: &PasswordHash,
    ) -> Result<bool, sqlx::Error> {
        let role = match user.role {
            Role::Organizer => "organizer",
            Role::Participant => "participant",
        };
        let result = sqlx::query(
            "INSERT INTO users (id, name, email, password_hash, role, created_at)
             VALUES ($1, $2, $3, $4, $5, now())
             ON CONFLICT (email) DO NOTHING",
        )
        .bind(user.id.0)
        .bind(user.name.as_str())
        .bind(user.email.as_str())
        .bind(&password_hash.0)
        .bind(role)
        .execute(&self.0)
        .await?;
        Ok(result.rows_affected() == 1)
    }

    pub async fn find_account(&self, email: &Email) -> Result<Option<Account>, sqlx::Error> {
        let row: Option<(Uuid, String, String)> =
            sqlx::query_as("SELECT id, role, password_hash FROM users WHERE email = $1")
                .bind(email.as_str())
                .fetch_optional(&self.0)
                .await?;
        let Some((id, role, password_hash)) = row else {
            return Ok(None);
        };
        let role = match role.as_str() {
            "organizer" => Role::Organizer,
            "participant" => Role::Participant,
            _ => return Err(sqlx::Error::Decode("unknown role".into())),
        };
        Ok(Some(Account {
            id: UserId(id),
            role,
            password_hash: PasswordHash(password_hash),
        }))
    }
}
