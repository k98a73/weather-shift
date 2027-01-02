# イベント

主催者がイベントを作成し、自分のイベントだけを変更・削除する。一覧と取得は誰でもできる。

## Sub-features

- `event-create`: 主催者なら 201 とイベント。任意の項目を省略すると、`description` は空文字、ほかは `null`。
- `event-read`: 認証なしで 200。
- `event-list`: ID の順に `{"items": [], "next_cursor": null}` の形で返す。`limit` は既定20、最大100。
- `event-update`: 送った項目だけを変える。`location_name`、`max_precipitation_probability`、`max_wind_speed_mps` は `null` で消せる。
- `event-delete`: 204、本文なし。その後の取得は 404。開催枠があるイベントの削除は[開催枠](slots.md)の手順で確認する。
- `event-unauthorized` / `event-forbidden`: 未認証は 401、参加者と所有者以外は 403。
- `event-invalid`: 検証ルールに反する値、UUID でない ID、不正な `limit` と `cursor` は 400。
- `event-audit`: 作成、変更、削除を `audit_logs` に1件ずつ残す。失敗した操作は残さない。
- `event-db-down`: DB に接続できなければ 503 と `code: unavailable`。

## How to get to it (user POV)

- `GET` / `POST <url>/api/v1/events`
- `GET` / `PATCH` / `DELETE <url>/api/v1/events/{id}`
- Swagger UI の「Authorize」にトークンを入れて、同じ操作を「Try it out」→「Execute」

## Driving it with verify-app.sh

Preconditions: `$V doctor <run>` が `ok:`。[登録とログイン](auth.md)の手順で、主催者2人（所有者と別の主催者）と参加者1人を登録し、それぞれの `access_token` を得る。以下の `<owner>`、`<other>`、`<participant>` はそのトークン、`<id>` は作成したイベントの `id`。

- **作成。** `WEATHER_SHIFT_TOKEN=<owner> $V req <run> event-create POST /api/v1/events '{"name":" 週末キャンプ ","latitude":35.5,"longitude":138.75,"location_name":"ふもとの広場","max_wind_speed_mps":10.5}'` → `201`。`name` は前後の空白がなく、`organizer_id` は所有者の ID、`description` は空文字、`max_precipitation_probability` は `null`。
- **取得。** `WEATHER_SHIFT_TOKEN` なしで `event-read` として `GET /api/v1/events/<id>` → `200`、本文は作成時と同じ。
- **一覧。** さらに2件作成し、`event-list-first` として `GET '/api/v1/events?limit=2'` → 2件と、2件目の ID の `next_cursor`。`event-list-last` として `&cursor=<next_cursor>` を付ける → 残りの1件と `next_cursor: null`。
- **権限。** `WEATHER_SHIFT_TOKEN` なしの作成を `event-unauthorized` → `401`、`WWW-Authenticate: Bearer`。`<participant>` での作成を `event-forbidden-participant`、`<other>` での `PATCH` と `DELETE` を `event-forbidden-update`、`event-forbidden-delete` として送る → `403`。もう一度取得し、イベントが変わっていないことを `event-forbidden-after` に残す。
- **変更。** `<owner>` で `event-update` として `PATCH` に `{"name":"平日キャンプ","location_name":null}` → `200`。`name` と `location_name` だけが変わる。
- **入力エラー。** `<owner>` で `{"latitude":90.1}` を `event-invalid-value`、`{"name":null}` を `event-invalid-null` として `PATCH` に送る。`GET /api/v1/events/1` を `event-invalid-id`、`GET '/api/v1/events?limit=101'` を `event-invalid-limit` として送る → すべて `400`、`code` が `invalid_request`。
- **削除。** `<owner>` で `event-delete` → `204`。`event-deleted` として取得し、`event-delete-again` としてもう一度削除する → `404`。
- **操作履歴。** `"${PG_BIN:-/opt/homebrew/opt/postgresql@18/bin}/psql" -h 127.0.0.1 -p <db_port> -U postgres -c "SELECT actor_id, action, target_type, target_id, detail FROM audit_logs ORDER BY id"` → 成功した作成、変更、削除だけが操作順に並び、`actor_id` は所有者の ID。結果を `evidence/event-audit.txt` に残す。
- **DB 障害。** `$V db-stop <run>` の後に `event-db-down` として一覧 → `503`、`code` が `unavailable`。`$V db-start <run>` の後に `event-db-recover` として一覧 → `200`。

## Gotchas

- `?` と `&` を含むパスは引用符で囲む。
- トークンは1時間で切れる。401 が返ったらログインし直す。
