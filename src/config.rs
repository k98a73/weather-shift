use std::env;
use std::net::SocketAddr;

pub struct Config {
    pub database_url: String,
    pub bind_address: SocketAddr,
    pub demo_mode: bool,
    pub jwt_secret: JwtSecret,
}

/// JWT の署名鍵。ログに出せないように `Debug` を実装しない。
pub struct JwtSecret(String);

impl JwtSecret {
    /// # Errors
    ///
    /// 32バイト未満の場合。HS256 の鍵は256ビット以上が必要（RFC 7518）。
    pub fn parse(value: String) -> Result<Self, String> {
        if value.len() < 32 {
            return Err("JWT_SECRET must be at least 32 bytes".to_owned());
        }
        Ok(Self(value))
    }

    pub(crate) fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl Config {
    /// # Errors
    ///
    /// `DATABASE_URL` か `JWT_SECRET` がない場合、`JWT_SECRET` が短すぎる場合、
    /// `BIND_ADDRESS` が `IP:ポート` の形式でない場合、`DEMO_MODE` が true/false 以外の場合。
    pub fn from_env() -> Result<Self, String> {
        Ok(Self {
            database_url: env::var("DATABASE_URL").map_err(|_| "DATABASE_URL is not set")?,
            bind_address: env::var("BIND_ADDRESS")
                .unwrap_or_else(|_| "127.0.0.1:8080".to_owned())
                .parse()
                .map_err(|error| format!("BIND_ADDRESS: {error}"))?,
            demo_mode: match env::var("DEMO_MODE") {
                Err(env::VarError::NotPresent) => false,
                Ok(value) if value == "false" => false,
                Ok(value) if value == "true" => true,
                _ => return Err("DEMO_MODE must be true or false".to_owned()),
            },
            jwt_secret: JwtSecret::parse(
                env::var("JWT_SECRET").map_err(|_| "JWT_SECRET is not set")?,
            )?,
        })
    }
}
