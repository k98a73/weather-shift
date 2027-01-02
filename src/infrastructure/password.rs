use std::sync::LazyLock;

use argon2::password_hash::phc;
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use tokio::task::spawn_blocking;

use crate::domain::user::Password;

/// Argon2id のハッシュ（PHC 形式）。ログに出せないように `Debug` を実装しない。
#[derive(Clone)]
pub struct PasswordHash(pub(super) String);

static DUMMY: LazyLock<PasswordHash> = LazyLock::new(|| hash_blocking(b"dummy"));

/// `Argon2::default()` は Argon2id。
fn hash_blocking(password: &[u8]) -> PasswordHash {
    let hash: phc::PasswordHash = Argon2::default()
        .hash_password(password)
        .expect("the default parameters accept any password we hash");
    PasswordHash(hash.to_string())
}

pub async fn hash(password: Password) -> PasswordHash {
    spawn_blocking(move || hash_blocking(password.as_bytes()))
        .await
        .expect("hashing does not panic")
}

/// 照合先がなくても同じ計算をする。応答時間の差から、メールが登録済みかを知られないため。
pub async fn verify(password: Password, hash: Option<PasswordHash>) -> bool {
    spawn_blocking(move || {
        let expected = hash.as_ref().unwrap_or(&DUMMY);
        let matches = Argon2::default()
            .verify_password(password.as_bytes(), expected.0.as_str())
            .is_ok();
        matches && hash.is_some()
    })
    .await
    .expect("verification does not panic")
}
