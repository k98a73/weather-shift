# テーブル定義

[論理データモデル](data-model.md)を PostgreSQL の表にしたものです。列の型は、指定がなければ `NOT NULL` です。`?` は NULL を許す列です。ID は `uuid`（UUIDv7 をアプリで発行）、日時は `timestamptz` です。

## 表

### users

| 列 | 型 | 制約 |
|---|---|---|
| id | uuid | 主キー |
| name | text | |
| email | text | 一意。小文字で保存 |
| password_hash | text | Argon2id |
| role | text | `organizer` / `participant` |
| created_at | timestamptz | |

### events

| 列 | 型 | 制約 |
|---|---|---|
| id | uuid | 主キー |
| organizer_id | uuid | users を参照 |
| name | text | |
| description | text | 既定は空文字 |
| latitude, longitude | double precision | 範囲を CHECK |
| location_name? | text | |
| max_precipitation_probability? | smallint | 0〜100 |
| max_wind_speed_mps? | double precision | 0より大きく100以下 |
| assessment_reset_at | timestamptz | 開催条件か位置を変えた日時。作成時は作成日時 |
| created_at | timestamptz | |

### event_slots

| 列 | 型 | 制約 |
|---|---|---|
| id | uuid | 主キー |
| event_id | uuid | events を参照 |
| starts_at, ends_at | timestamptz | `starts_at < ends_at`、差は7日以内 |
| capacity | integer | 1〜10,000 |
| reserved_count | integer | `0 <= reserved_count <= capacity` |
| cancelled_at? | timestamptz | |
| assessment_reset_at | timestamptz | 日時を変えた日時。作成時は作成日時 |
| created_at | timestamptz | |

`reserved_count` は、その開催枠の取消済みでない予約と、その開催枠を振替先にした仮確保の合計です。

### reservations

| 列 | 型 | 制約 |
|---|---|---|
| id | uuid | 主キー |
| slot_id | uuid | event_slots を参照 |
| participant_id | uuid | users を参照 |
| status | text | `confirmed` / `reschedule_pending` / `cancelled` / `completed` |
| created_at | timestamptz | 予約順の基準。同じ日時は id の順 |
| waiting_since? | timestamptz | `reschedule_pending` のときだけ値を持つ（CHECK） |

### holds

| 列 | 型 | 制約 |
|---|---|---|
| id | uuid | 主キー。再割り当てのたびに新規発行 |
| reservation_id | uuid | 一意。reservations を参照 |
| slot_id | uuid | 振替先。event_slots を参照 |
| expires_at | timestamptz | |

### weather_assessments

| 列 | 型 | 制約 |
|---|---|---|
| id | uuid | 主キー |
| slot_id | uuid | event_slots を参照。開催枠と一緒に削除 |
| result | text | `met` / `unmet` / `pending` |
| precipitation_probability? | smallint | 期間内の最大値 |
| wind_speed_mps?, temperature_celsius? | double precision | 期間内の最大値 |
| reasons | text[] | 超えた条件。なければ空 |
| fetched_at? | timestamptz | 予報の取得日時。`pending` は NULL |
| assessed_at | timestamptz | |
| actor | text | `scheduled` / `organizer` |

### webhooks

| 列 | 型 | 制約 |
|---|---|---|
| organizer_id | uuid | 主キー。users を参照 |
| registration_id | uuid | 一意。登録のたびに新規発行 |
| url | text | |
| secret_ciphertext, secret_nonce | bytea | [署名鍵の暗号化](security.md#署名鍵) |
| updated_at | timestamptz | |

### deliveries

| 列 | 型 | 制約 |
|---|---|---|
| id | uuid | 主キー。通知の `id` |
| organizer_id | uuid | users を参照 |
| registration_id | uuid | 通知作成時の登録 ID。再登録後も残すため外部キーにしない |
| type | text | [出来事の種類](../api/external.md) |
| payload | jsonb | |
| status | text | `pending` / `succeeded` / `failed` |
| attempts | integer | |
| next_attempt_at | timestamptz | |
| created_at | timestamptz | |

### idempotency_keys

| 列 | 型 | 制約 |
|---|---|---|
| user_id, operation, key | uuid, text, text | 複合主キー |
| request_hash | bytea | 操作の対象と本文の SHA-256 |
| response_status? | smallint | |
| response_body? | jsonb | |
| created_at | timestamptz | |

### audit_logs

| 列 | 型 | 制約 |
|---|---|---|
| id | uuid | 主キー |
| actor_id? | uuid | NULL はシステム |
| action | text | |
| target_type, target_id | text, uuid | 削除後も残すため外部キーにしない |
| detail | jsonb | 判定の根拠など |
| created_at | timestamptz | |

## インデックス

```sql
CREATE UNIQUE INDEX reservations_active_uq ON reservations (participant_id, slot_id)
  WHERE status IN ('confirmed', 'reschedule_pending');
CREATE INDEX reservations_slot_idx ON reservations (slot_id, created_at, id);
CREATE INDEX reservations_participant_idx ON reservations (participant_id, created_at, id);
CREATE INDEX reservations_waiting_idx ON reservations (waiting_since) WHERE status = 'reschedule_pending';
CREATE INDEX holds_slot_idx ON holds (slot_id);
CREATE INDEX holds_expires_idx ON holds (expires_at);
CREATE INDEX events_organizer_idx ON events (organizer_id);
CREATE INDEX event_slots_event_idx ON event_slots (event_id, starts_at, id);
CREATE INDEX event_slots_starts_idx ON event_slots (starts_at) WHERE cancelled_at IS NULL;
CREATE INDEX weather_assessments_slot_idx ON weather_assessments (slot_id, assessed_at DESC);
CREATE INDEX deliveries_due_idx ON deliveries (next_attempt_at) WHERE status = 'pending';
CREATE INDEX idempotency_keys_created_idx ON idempotency_keys (created_at);
```

外部キーは、weather_assessments を除いて削除を連鎖させません。
