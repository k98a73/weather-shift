# API ドキュメント

API の利用者が Swagger UI で仕様を読み、そのまま試せる。

## Sub-features

- `docs-ui`: Swagger UI が表示される。
- `docs-openapi`: OpenAPI 文書に、公開している操作と応答がある。

## How to get to it (user POV)

- ブラウザで `<url>/swagger-ui`
- `GET <url>/api-docs/openapi.json`

## Driving it with verify-app.sh

Preconditions: `$V doctor <run>` が `ok:`。

- **文書。** `$V req <run> docs-openapi GET /api-docs/openapi.json` → `200`。`paths."/health".get.responses` に `200` と `503` があり、`503` は `application/problem+json`。`/api/v1/auth/register` と `/api/v1/auth/login` の `post`、`/api/v1/events` の `get` と `post`、`/api/v1/events/{id}` の `get`、`patch`、`delete`、`/api/v1/events/{id}/slots` の `get` と `post`、`/api/v1/slots/{id}` の `get`、`patch`、`delete` もある。イベントと開催枠の `post`、`patch`、`delete` にだけ `security` の `bearer` が付く。
- **UI。** Browser ペインで `<url>/swagger-ui` を開く → `GET /health` の操作が表示される。「Authorize」が表示され、[主催者としてログイン](auth.md)して得たトークンを入れ、`POST /api/v1/events` で[イベントの作成例](events.md)の JSON を送ると 201 を返す。参加者のトークンでは 403 になる。スクリーンショットを残す。

## Gotchas

- `/swagger-ui` は `/swagger-ui/` へリダイレクトする。`curl` で追うなら `/swagger-ui/` を指定する。
- UI は JavaScript で描画するので、HTML の取得だけでは表示を確認できない。
- スクリーンショットの結果に保存先のパスが出たら、`cleanup` の前後を問わず `evidence/` にコピーする。パスが出なければ、`evidence/` に画像が残らないことを報告する。
- 起動直後は描画が終わっていないことがある。数秒待ってから確認する。
