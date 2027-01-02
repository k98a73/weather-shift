use crate::config::JwtSecret;
use crate::domain::user::{Role, UserId};
use crate::infrastructure::jwt::Jwt;

#[derive(Clone)]
pub struct Authenticate {
    tokens: Jwt,
}

#[derive(Clone, Copy)]
pub struct AuthenticatedUser {
    pub id: UserId,
    pub role: Role,
}

impl Authenticate {
    #[must_use]
    pub fn new(secret: &JwtSecret) -> Self {
        Self {
            tokens: Jwt::new(secret),
        }
    }

    /// 署名か形式が正しくない場合と、有効期限が切れた場合は `None` を返す。
    #[must_use]
    pub fn run(&self, token: &str) -> Option<AuthenticatedUser> {
        let (id, role) = self.tokens.verify(token)?;
        Some(AuthenticatedUser { id, role })
    }
}
