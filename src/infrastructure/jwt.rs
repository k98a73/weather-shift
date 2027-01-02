use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::config::JwtSecret;
use crate::domain::user::{Role, UserId};

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: Uuid,
    role: Role,
    exp: u64,
}

#[derive(Clone)]
pub struct Jwt {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    validation: Validation,
}

impl Jwt {
    pub fn new(secret: &JwtSecret) -> Self {
        let mut validation = Validation::new(Algorithm::HS256);
        // 既定の60秒の猶予をなくし、`exp` の時刻ちょうどから期限切れにする（RFC 7519）。
        validation.leeway = 0;
        validation.reject_tokens_expiring_in_less_than = 1;
        Self {
            encoding_key: EncodingKey::from_secret(secret.as_bytes())
                .expect("JwtSecret is not empty"),
            decoding_key: DecodingKey::from_secret(secret.as_bytes())
                .expect("JwtSecret is not empty"),
            validation,
        }
    }

    pub fn issue(&self, id: UserId, role: Role, lifetime_seconds: u64) -> String {
        let claims = Claims {
            sub: id.0,
            role,
            exp: jsonwebtoken::get_current_timestamp() + lifetime_seconds,
        };
        jsonwebtoken::encode(&Header::new(Algorithm::HS256), &claims, &self.encoding_key)
            .expect("the claims are serializable")
    }

    pub fn verify(&self, token: &str) -> Option<(UserId, Role)> {
        let claims = jsonwebtoken::decode::<Claims>(token, &self.decoding_key, &self.validation)
            .ok()?
            .claims;
        Some((UserId(claims.sub), claims.role))
    }
}
