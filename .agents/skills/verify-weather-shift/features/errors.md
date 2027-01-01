# エラー応答

API の利用者は、存在しないパスや使えないメソッドに対して RFC 9457 の problem details を受け取る。

## Sub-features

- `error-not-found`: 未知のパスは 404 と `code: not_found`。
- `error-method`: 対応しないメソッドは 405 と `code: method_not_allowed`、`allow` ヘッダー。

## How to get to it (user POV)

- 任意の HTTP クライアントで、定義のないパスやメソッドを呼ぶ。

## Driving it with verify-app.sh

Preconditions: `$V doctor <run>` が `ok:`。

- **404。** `$V req <run> error-not-found GET /api/v1/unknown` → `404`、`content-type: application/problem+json`、本文の `type` が `about:blank`、`status` が 404、`code` が `not_found`、`detail` が空でない。
- **405。** `$V req <run> error-method POST /health` → `405`、`allow: GET,HEAD`、`code` が `method_not_allowed`。

## Gotchas

- 期待値の正本は [docs/api/specification.md](../../../../docs/api/specification.md)。実装と食い違ったら、確認の失敗として報告する。
