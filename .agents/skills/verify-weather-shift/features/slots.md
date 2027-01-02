# 開催枠

主催者が自分のイベントに開催枠を追加し、変更・削除する。一覧と取得は誰でもでき、残席数（`available`）を返す。

## Sub-features

- `slot-create`: イベントの所有者なら 201 と開催枠。日時は UTC に直して返し、`available` は `capacity` と同じ。
- `slot-read`: 認証なしで 200。
- `slot-list`: 開始日時の順に `{"items": [], "next_cursor": null}` の形で返す。`limit` は既定20、最大100。`cursor` が指す開催枠を削除しても続きを読める。
- `slot-update`: 送った項目だけを変える。
- `slot-ended`: 終了した開催枠の日時の変更は 409 と `code: invalid_state`。定員だけなら変更できる。
- `slot-delete`: 204、本文なし。その後の取得は 404。中止した開催枠は 409 と `code: slot_cancelled`。
- `slot-event-delete`: イベントの削除で開催枠も消える。中止した開催枠が1つでもあれば 409 と `code: slot_cancelled` を返し、何も消さない。
- `slot-unauthorized` / `slot-forbidden`: 未認証は 401、参加者と所有者以外は 403。
- `slot-invalid`: 過去の開始日時、7日を超える長さ、1〜10,000以外の定員、不正な `limit` と `cursor` は 400。
- `slot-audit`: 追加、変更、削除を `audit_logs` に1件ずつ残す。イベントと一緒に削除した開催枠も残す。

## How to get to it (user POV)

- `GET` / `POST <url>/api/v1/events/{id}/slots`
- `GET` / `PATCH` / `DELETE <url>/api/v1/slots/{id}`
- Swagger UI の「Authorize」にトークンを入れて、同じ操作を「Try it out」→「Execute」

## Driving it with verify-app.sh

Preconditions: `$V doctor <run>` が `ok:`。[イベント](events.md)の手順と同じ `<owner>`、`<other>`、`<participant>` のトークンと、`<owner>` が作成したイベントの ID `<event>` がある。`<slot>` は追加した開催枠の `id`。`<psql>` は `"${PG_BIN:-/opt/homebrew/opt/postgresql@18/bin}/psql" -h 127.0.0.1 -p <db_port> -U postgres`。

- **追加。** `WEATHER_SHIFT_TOKEN=<owner> $V req <run> slot-create POST /api/v1/events/<event>/slots '{"starts_at":"2100-01-01T10:00:00+09:00","ends_at":"2100-01-01T03:30:00Z","capacity":20}'` → `201`。`starts_at` は `2100-01-01T01:00:00Z`、`available` は 20、`cancelled_at` は `null`。
- **取得。** `WEATHER_SHIFT_TOKEN` なしで `slot-read` として `GET /api/v1/slots/<slot>` → `200`、本文は追加時と同じ。
- **一覧。** `starts_at` を `2100-01-01T00:00:00Z` にした開催枠を2件追加する。`slot-list-first` として `GET '/api/v1/events/<event>/slots?limit=2'` → 追加した2件と `next_cursor`。2件目を `slot-list-delete` として削除してから、`slot-list-last` として `&cursor=<next_cursor>` を付ける → `<slot>` の1件と `next_cursor: null`。
- **権限。** `WEATHER_SHIFT_TOKEN` なしの追加を `slot-unauthorized` → `401`。`<participant>` での追加を `slot-forbidden-participant`、`<other>` での追加、`PATCH`、`DELETE` を `slot-forbidden-create`、`slot-forbidden-update`、`slot-forbidden-delete` として送る → `403`。もう一度取得し、開催枠が変わっていないことを `slot-forbidden-after` に残す。
- **変更。** `<owner>` で `slot-update` として `PATCH` に `{"capacity":30}` → `200`。`capacity` と `available` だけが変わる。
- **入力エラー。** `<owner>` で `{"capacity":10001}` を `slot-invalid-capacity`、`{"starts_at":"2020-01-01T00:00:00Z","ends_at":"2020-01-02T00:00:00Z"}` を `slot-invalid-past`、`{"ends_at":"2100-01-09T00:00:00Z"}` を `slot-invalid-length` として `PATCH` に送る。一覧の `?cursor=abc` を `slot-invalid-cursor` として送る → すべて `400`、`code` が `invalid_request`。
- **終了後。** `<psql> -c "UPDATE event_slots SET starts_at = now() - interval '2 hours', ends_at = now() - interval '1 hour' WHERE id = '<slot>'"` で終了した状態にする（API では作れない）。`<owner>` で `slot-ended-dates` として `PATCH` に `{"ends_at":"2100-01-01T00:00:00Z"}` → `409`、`code` が `invalid_state`。`slot-ended-capacity` として `{"capacity":40}` → `200`。
- **中止した開催枠。** 中止の API はまだないため、`<psql> -c "UPDATE event_slots SET cancelled_at = now() WHERE id = '<slot>'"` で中止した状態にする。`slot-cancelled-delete` として開催枠を、`slot-cancelled-event-delete` としてイベントを削除する → どちらも `409`、`code` が `slot_cancelled`。一覧を `slot-cancelled-after` として送り、開催枠がすべて残っていることを確かめる。
- **削除。** `<psql> -c "UPDATE event_slots SET cancelled_at = NULL"` で戻し、`<owner>` で `slot-delete` → `204`。`slot-deleted` として取得する → `404`。続けて `slot-event-delete` としてイベントを削除する → `204`。残っていた1件の取得を `slot-event-deleted` として送る → `404`。
- **操作履歴。** `<psql> -c "SELECT actor_id, action, target_type, target_id FROM audit_logs ORDER BY id"` → 成功した操作だけが操作順に並ぶ。イベントの削除では、開催枠ごとの `event_slot.delete` の後に `event.delete` がある。結果を `evidence/slot-audit.txt` に残す。

## Gotchas

- `cursor` は開始日時と ID をつないだ文字列。`next_cursor` の値をそのまま渡す。
- 進行中の開催枠は、開始が過去のため、終了日時だけを変えると 400 になる。
