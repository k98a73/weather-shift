pub mod auth;
pub mod events;
pub mod health;

use serde::Deserialize;

// Serde は構造体を配列からも復元するため、flatten でトップレベルをオブジェクトに限定する。
#[derive(Deserialize)]
pub struct Object<T> {
    #[serde(flatten)]
    fields: T,
}
