# API 入出力仕様

エンドポイントの一覧は [endpoints.md](endpoints.md) を参照してください。ここでは項目、権限、応答を定めます。値の検証ルールは OpenAPI にも反映します。

## 共通

- 本文は JSON、項目名は snake_case、ID は UUIDv7 です。
- 日時は RFC 3339 です。保存と応答は UTC です。
- 認証は `Authorization: Bearer <JWT>` です。有効期限は1時間で、切れたら再ログインします。
- 一覧は `limit`（既定20、最大100）と `cursor` でページ分割し、`{"items": [], "next_cursor": null}` を返します。並び順は、イベントが ID、開催枠が開始日時、予約が作成日時です。

### 検証ルール

| 項目 | ルール |
|---|---|
| 利用者とイベントの名前 | 前後の空白を除いて1〜100文字 |
| `description` / `location_name` | 2,000文字以内 / 200文字以内 |
| `email` | 254文字以内。小文字に揃える |
| `latitude` / `longitude` | ±90 / ±180 |
| `max_precipitation_probability` | 0〜100の整数 |
| `max_wind_speed_mps` | 0より大きく100以下 |
| `capacity` | 1〜10,000 |
| 開催枠の日時 | 開始は現在より後、長さは7日以内 |
| Webhook の `url` | 2,048文字以内の https。ポートは443だけ |
| `Idempotency-Key` | 1〜255文字 |

### エラー

[RFC 9457](https://www.rfc-editor.org/rfc/rfc9457) の `application/problem+json` に `code` を加えます。

```json
{"type": "about:blank", "title": "Conflict", "status": 409, "code": "slot_full", "detail": "開催枠が満席です。"}
```

| 状態 | code | 場面 |
|---|---|---|
| 400 | `invalid_request` | 形式や値が不正 |
| 401 | `unauthorized` / `invalid_credentials` | 未認証、期限切れ / ログイン失敗 |
| 403 | `demo_restricted` | 公開デモでの新規登録・Webhook 登録（変更を含む） |
| 403 | `forbidden` | ロールが違う、所有者でない |
| 404 | `not_found` | 対象がない |
| 405 | `method_not_allowed` | パスが対応していないメソッド |
| 409 | `email_taken` | 登録済みのメール |
| 409 | `slot_full` / `slot_cancelled` / `slot_started` | 予約できない（`slot_cancelled` は中止した開催枠やそのイベントの削除でも返す） |
| 409 | `already_reserved` / `hold_exists` | 予約済み / 同じ開催枠に仮確保がある |
| 409 | `hold_changed` | 振替中だが仮確保がない、または ID が異なる。予約を再取得し、再確認する |
| 409 | `invalid_state` / `hold_expired` | 状態に合わない操作 / 仮確保の期限切れ |
| 409 | `has_reservations` / `capacity_too_small` | 予約や仮確保があり削除や日時変更ができない / 定員が不足 |
| 409 | `idempotency_conflict` | 有効期間内に同じキーで内容が違う |
| 503 | `unavailable` | DB 接続不可、または手動判定の処理期限を超過 |

## 認証

| API | 入力 | 成功時 |
|---|---|---|
| `POST /auth/register` | `name`, `email`, `password`, `role`（`organizer` / `participant`） | 201 利用者 `{id, name, email, role}` |
| `POST /auth/login` | `email`, `password` | 200 `{access_token, token_type: "Bearer", expires_in: 3600}` |

パスワードは15〜128文字で、文字種の組み合わせは求めません。

## イベントと開催枠

イベント: `{id, organizer_id, name, description, latitude, longitude, location_name, max_precipitation_probability, max_wind_speed_mps}`
開催枠: `{id, event_id, starts_at, ends_at, capacity, available, cancelled_at}`

| API | 権限 | 入力 | 成功時 |
|---|---|---|---|
| `GET /events`, `GET /events/{id}` | 不要 | — | 200 |
| `POST /events` | 主催者 | `name`, `latitude`, `longitude` は必須。`description`, `location_name`, 上限値は任意 | 201 |
| `PATCH /events/{id}` | 所有者 | 変更する項目 | 200 |
| `DELETE /events/{id}` | 所有者 | — | 204 |
| `GET /events/{id}/slots`, `GET /slots/{id}` | 不要 | — | 200 |
| `POST /events/{id}/slots` | 所有者 | `starts_at`, `ends_at`, `capacity` | 201 |
| `PATCH /slots/{id}` | 所有者 | 変更する項目 | 200 |
| `DELETE /slots/{id}` | 所有者 | — | 204 |

## 予約

予約: `{id, slot_id, status, created_at, hold}`
`status` は `confirmed` / `reschedule_pending` / `cancelled` / `completed`、`hold` は `{id, slot_id, expires_at}` または `null` です。

| API | 権限 | 入力 | 成功時 |
|---|---|---|---|
| `POST /slots/{id}/reservations` | 参加者 | `Idempotency-Key` ヘッダー（必須） | 201 予約 |
| `GET /reservations/{id}` | 本人 | — | 200 予約 |
| `DELETE /reservations/{id}` | 本人 | — | 200 取消後の予約 |
| `GET /me/reservations` | 参加者 | — | 200 一覧 |
| `GET /slots/{id}/reservations` | 所有者 | — | 200 一覧（予約に `participant: {name, email}` を追加） |
| `POST /reservations/{id}/confirm` | 本人 | `hold_id`（必須、画面で確認した `hold.id`） | 200 振替先で確定した予約 |
| `POST /reservations/{id}/decline` | 本人 | `hold_id`（必須、画面で確認した `hold.id`） | 200 キャンセルになった予約 |

## 天候判定・中止・振替

応答の形は [weather-risk.md](weather-risk.md) を参照してください。

| API | 権限 | 内容 | 成功時 |
|---|---|---|---|
| `GET /slots/{id}/weather-risk` | 不要 | 対象なら最新の判定か未判定、対象外なら `not_applicable` を返します。気象 API は呼びません | 200 |
| `POST /slots/{id}/weather-risk` | 所有者 | いま判定して保存し、必要なら通知します。開始前の72時間以内で、未中止かつ開催条件がある開催枠だけです（それ以外は `invalid_state`） | 200 |
| `GET /slots/{id}/alternatives` | 不要 | 開始まで30時間以上ある振替先の候補 `{slot_id, starts_at, available_slots, risk_level}` | 200 |
| `POST /slots/{id}/cancel` | 所有者 | 中止を確定し、振替を始めます。終了前の開催枠だけです | 200 開催枠 |

## 通知とヘルスチェック

| API | 権限 | 入力 | 成功時 |
|---|---|---|---|
| `PUT /me/webhook` | 主催者 | `url` | 200 `{url, secret}`。登録のたびに署名鍵を発行し直します |
| `GET /health` | 不要 | — | 200（マイグレーション完了後、DB 疎通を確認） |

公開デモでは架空の利用者でログインします。`POST /auth/register` と `PUT /me/webhook` は `403 demo_restricted` を返し、データを変更しません。
