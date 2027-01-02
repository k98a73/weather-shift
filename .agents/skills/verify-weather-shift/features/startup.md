# 起動と停止

運用者がアプリを起動すると、マイグレーションを終えてから待ち受けを始める。設定や DB に問題があれば起動に失敗し、SIGTERM で停止する。

## Sub-features

- `startup-migrate`: 空の DB に `_sqlx_migrations` を作る。
- `startup-no-url`: `DATABASE_URL` がなければ、理由を出して失敗する。
- `startup-jwt-secret`: `JWT_SECRET` がないか32バイト未満なら、理由を出して失敗する。
- `startup-demo-mode`: `DEMO_MODE` は未設定なら `false`。`true` では[新規登録を拒否する](auth.md#公開デモの登録制限)。`true` と `false` 以外の値を指定すると起動に失敗する。
- `startup-no-db`: DB に接続できなければ失敗する。
- `startup-sigterm`: SIGTERM で終了する。

## How to get to it (user POV)

- `DATABASE_URL` と `JWT_SECRET`（任意で `BIND_ADDRESS` と `DEMO_MODE`）を設定してバイナリを起動する。
- 停止するときは SIGTERM を送る。

## Driving it with verify-app.sh

Preconditions: `cargo build --locked` が成功する。`startup-migrate` と `startup-sigterm` は起動中の run が要る。

- **マイグレーション。** `launch` の後、`"${PG_BIN:-/opt/homebrew/opt/postgresql@18/bin}/psql" -h 127.0.0.1 -p <db_port> -U postgres -c 'SELECT version, success FROM _sqlx_migrations'` → `migrations/` の SQL と同じ番号があり、すべて `success` が `t`。`<db_port>` は `doctor` の出力にある。結果を `evidence/startup-migrate.txt` に残す。
- **URL なし。** `env -u DATABASE_URL BIND_ADDRESS=127.0.0.1:0 target/debug/weather-shift` → 終了コードが 0 以外、stderr に `DATABASE_URL`。
- **署名鍵なし・短い署名鍵。** `env -u JWT_SECRET DATABASE_URL=postgres://127.0.0.1:1/none target/debug/weather-shift` と、`JWT_SECRET=short` を付けた場合 → どちらも終了コードが 0 以外、stderr に `JWT_SECRET`。
- **デモ設定の誤り。** `DEMO_MODE=invalid DATABASE_URL=postgres://127.0.0.1:1/none BIND_ADDRESS=127.0.0.1:0 target/debug/weather-shift` → 終了コードが 0 以外、stderr に `DEMO_MODE must be true or false`。
- **DB なし。** `DATABASE_URL=postgres://127.0.0.1:1/none JWT_SECRET=local-only-jwt-secret-for-startup BIND_ADDRESS=127.0.0.1:0 target/debug/weather-shift` → 終了コードが 0 以外。`listening` は出ない。
- **SIGTERM。** `$V app-stop <run>` → 成功で戻る（5 秒以内に終了しなければ失敗する）。その後 `curl "$($V url <run>)/health"` は接続できない。

## Gotchas

- 失敗系は run の外でバイナリを直接起動する。出力と終了コードは自分で `evidence/<name>.txt` に保存する。
- `app-stop` の後、その run ではアプリを再起動できない。`cleanup` して `launch` し直す。
