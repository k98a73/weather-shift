fn main() {
    // sqlx::migrate! は新しい SQL の追加を検知できず、適用されないままビルド済みになる。
    println!("cargo:rerun-if-changed=migrations");
}
