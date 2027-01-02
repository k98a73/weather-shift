use std::sync::LazyLock;

use argon2::password_hash::phc;
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use tokio::sync::Semaphore;
use tokio::task::spawn_blocking;

use crate::domain::user::Password;

// 1回の計算が約19 MiB を使う。同時数を絞らないと、ログインが集中したときにメモリが尽きる。
static PERMITS: Semaphore = Semaphore::const_new(4);

#[derive(Clone)]
pub struct PasswordHash(pub(super) String);

static TIMING_EQUALIZER_HASH: LazyLock<PasswordHash> = LazyLock::new(|| hash_blocking(b"dummy"));

fn hash_blocking(password: &[u8]) -> PasswordHash {
    let hash: phc::PasswordHash = Argon2::default()
        .hash_password(password)
        .expect("the default parameters accept any password we hash");
    PasswordHash(hash.to_string())
}

/// 要求が途中で打ち切られても計算は続くため、許可は計算する側が持つ。
async fn run_limited<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    let permit = PERMITS.acquire().await.expect("PERMITS is never closed");
    spawn_blocking(move || {
        let _permit = permit;
        work()
    })
    .await
    .expect("Argon2 does not panic")
}

pub async fn hash(password: Password) -> PasswordHash {
    run_limited(move || hash_blocking(password.as_bytes())).await
}

pub async fn verify(password: Password, hash: Option<PasswordHash>) -> bool {
    run_limited(move || {
        let expected = hash.as_ref().unwrap_or(&TIMING_EQUALIZER_HASH);
        let matches = Argon2::default()
            .verify_password(password.as_bytes(), expected.0.as_str())
            .is_ok();
        matches && hash.is_some()
    })
    .await
}
