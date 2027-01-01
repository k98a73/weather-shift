use std::env;
use std::net::SocketAddr;

pub struct Config {
    pub database_url: String,
    pub bind_address: SocketAddr,
}

impl Config {
    /// # Errors
    ///
    /// `DATABASE_URL` がない場合と、`BIND_ADDRESS` が `IP:ポート` の形式でない場合。
    pub fn from_env() -> Result<Self, String> {
        Ok(Self {
            database_url: env::var("DATABASE_URL").map_err(|_| "DATABASE_URL is not set")?,
            bind_address: env::var("BIND_ADDRESS")
                .unwrap_or_else(|_| "127.0.0.1:8080".to_owned())
                .parse()
                .map_err(|error| format!("BIND_ADDRESS: {error}"))?,
        })
    }
}
