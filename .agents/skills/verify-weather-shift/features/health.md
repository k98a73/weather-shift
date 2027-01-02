# ヘルスチェック

運用者や監視が `GET /health` で、DB に接続できる状態かを確認する。

## Sub-features

- `health-up`: 接続できれば 200、本文なし。
- `health-down`: DB に接続できなければ 503 と `code: unavailable`。
- `health-recover`: DB が戻れば、再起動なしで 200 に戻る。

## How to get to it (user POV)

- `GET <url>/health`
- `HEAD <url>/health`
- Swagger UI の `GET /health` で「Try it out」→「Execute」

## Driving it with verify-app.sh

Preconditions: `$V doctor <run>` が `ok:`。

- **正常。** `$V req <run> health-up GET /health` → `200 OK`、`content-length: 0`。
- **HEAD。** `$V req <run> health-head HEAD /health` → `200 OK`。
- **DB 停止。** `$V db-stop <run>` の後、`$V req <run> health-down GET /health` → 約 3 秒以内に `503`、`content-type: application/problem+json`、本文の `code` が `unavailable`。`evidence/app.log` に `database is unavailable` が出る。
- **復旧。** `$V db-start <run>` の後、`$V req <run> health-recover GET /health` → `200 OK`。
- **Swagger UI。** Browser ペインで `<url>/swagger-ui` を開き、`GET /health` を実行する。画面の応答コードが 200 で、スクリーンショットを残す。

## Gotchas

- 503 は接続の取得を 3 秒待ってから返る。
- `db-stop` 中の `doctor` は失敗するのが正しい。
