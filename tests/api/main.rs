//! 実 PostgreSQL に接続してアプリを起動し、HTTP で検証する。
//! `#[sqlx::test]` が `DATABASE_URL` のサーバーに、テストごとの使い捨て DB を作る。

mod docs;
mod errors;
mod health;
mod startup;
mod support;
