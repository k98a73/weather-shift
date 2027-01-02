# 登録とログイン

API の利用者が主催者か参加者として登録し、ログインして1時間有効な JWT を受け取る。

## Sub-features

- `auth-register`: 201 と利用者。メールは小文字に揃う。パスワードは Argon2id でハッシュ化して保存する。
- `auth-demo-register`: 公開デモでは新規登録が 403 と `code: demo_restricted`。
- `auth-email-taken`: 大文字と小文字だけが違うメールも、登録済みなら 409 と `code: email_taken`。
- `auth-invalid`: 検証ルールに反する値と、読み取れない本文は 400 と `code: invalid_request`。
- `auth-login`: 200 と `access_token`、`token_type: Bearer`、`expires_in: 3600`。
- `auth-login-failed`: パスワード違いも未登録のメールも、401 と `code: invalid_credentials` で本文が同じ。
- `auth-db-down`: DB に接続できなければ 503 と `code: unavailable`。

## How to get to it (user POV)

- `POST <url>/api/v1/auth/register`
- `POST <url>/api/v1/auth/login`
- Swagger UI の同じ操作で「Try it out」→「Execute」

## Driving it with verify-app.sh

Preconditions: `$V doctor <run>` が `ok:`。本文には架空のデータだけを使う。`<password>` は `correct horse battery staple` に置き換える（手順に直接書くと、秘密情報のスキャンに検出される）。

- **登録。** `$V req <run> auth-register POST /api/v1/auth/register '{"name":"山田太郎","email":"Taro@Example.com","password":"<password>","role":"organizer"}'` → `201`、本文は `id`、`name`、`email`、`role` だけで、`email` は `taro@example.com`。
- **保存された値。** `"${PG_BIN:-/opt/homebrew/opt/postgresql@18/bin}/psql" -h 127.0.0.1 -p <db_port> -U postgres -c "SELECT email, role, left(password_hash, 30) FROM users"` → `email` は小文字、ハッシュは `$argon2id$` で始まる。結果を `evidence/auth-stored.txt` に残す。
- **登録済み。** 同じ本文の `email` を `TARO@example.com` に変えて `auth-email-taken` として送る → `409`、`code` が `email_taken`。
- **入力エラー。** `password` を14文字にして `auth-invalid-password`、本文を `{` にして `auth-invalid-json` として送る → どちらも `400`、`code` が `invalid_request`。
- **ログイン。** `$V req <run> auth-login POST /api/v1/auth/login '{"email":"taro@example.com","password":"<password>"}'` → `200`。`access_token` の1つ目と2つ目の部分を base64url でデコードすると、`alg` が `HS256`、`sub` が登録時の `id`、`role` が `organizer`、`exp` が約1時間後。
- **ログイン失敗。** パスワードを変えて `auth-login-wrong-password`、未登録のメールにして `auth-login-unknown-email` として送る → どちらも `401`、本文が一致し、`code` が `invalid_credentials`。
- **DB 障害。** `$V db-stop <run>` の後に `auth-db-down` としてログイン → `503`、`code` が `unavailable`。`$V db-start <run>` の後に `auth-db-recover` としてログイン → `200`。
- **ログ。** `grep -cE 'correct horse|argon2id|eyJ' evidence/app.log` → `0`。

## 公開デモの登録制限

通常の確認を終えてから、ローカルで次の手順を実行する。

1. `DEMO_MODE=true $V launch` で起動し、新しい run ID で `$V doctor <run>` が `ok:` を返すことを確認する。
2. 上の「登録」と同じ本文を `auth-demo-register` として送る → `403`、`code` が `demo_restricted`。
3. 同じメールとパスワードで `auth-demo-login` としてログインする → 新規登録されていないため `401`、`code` が `invalid_credentials`。
4. `$V cleanup <run>` でデモ用の run を終了する。

## Gotchas

- `unauthorized` と `forbidden` は、認証が必要な[イベント](events.md)の手順で確認する。
- 署名鍵は `launch` のたびに作り直すので、別の run のトークンは使えない。
