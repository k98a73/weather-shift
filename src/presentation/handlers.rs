pub mod auth;
pub mod event_slots;
pub mod events;
pub mod health;

use serde::Deserialize;

use crate::presentation::error::ApiError;

// Serde は構造体を配列からも復元するため、flatten でトップレベルをオブジェクトに限定する。
#[derive(Deserialize)]
pub struct Object<T> {
    #[serde(flatten)]
    fields: T,
}

fn default_limit() -> u8 {
    20
}

fn check_limit(limit: u8) -> Result<u8, ApiError> {
    if !(1..=100).contains(&limit) {
        return Err(ApiError::InvalidRequest(
            "limit は1〜100で指定してください。",
        ));
    }
    Ok(limit)
}
