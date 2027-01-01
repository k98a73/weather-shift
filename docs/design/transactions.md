# トランザクションとロック

分離レベルは READ COMMITTED です。

## ロックの順序

同じイベント内の複数の開催枠や予約にまたがる処理は、最初にイベントの行をロックして、イベント内で直列にします。

```sql
SELECT id FROM events WHERE id = $1 FOR NO KEY UPDATE;
```

ロックの後で対象を読み直し、条件を確かめてから更新します。順序は、イベント、開催枠、予約と仮確保の順です。

新規予約はイベント行をロックしないため、開催枠の定員・日時の変更と、開催枠・イベントの削除では、条件を確かめる前に対象の開催枠の行もロックします（イベントの削除では全開催枠を `id` の順）。

```sql
SELECT id FROM event_slots WHERE id = $1 FOR UPDATE;
```

ロックを待った新規予約は、変更後の行で条件を判定し直します。

| イベント行をロックする | ロックしない |
|---|---|
| 中止、振替の承認・辞退、予約の取消、仮確保と振替待ちの期限切れ、再割り当て、予約の完了、イベントと開催枠の変更・削除、開催枠の追加、天候判定の保存 | 新規予約、参照、通知の送信 |

新規予約は開催枠1行だけを取り合うため、イベント行を待ちません。定期処理は、対象1件（またはイベント1件）ごとに別のトランザクションにします。

## 予約

1. 冪等性キーを `INSERT ... ON CONFLICT DO NOTHING RETURNING created_at` で登録します。登録できなければ同じ複合主キーの行を別の文で `SELECT ... FOR UPDATE` します。
   - 定期削除で行が消えていれば、登録からやり直します。
   - ロック後の `clock_timestamp()` が `created_at + interval '24 hours'` 未満なら、要求が一致するときだけ保存済みの応答を返し、違えば `idempotency_conflict` にします。
   - 期限以降はロックした行の要求ハッシュと作成日時を更新し、応答の2列を NULL に戻して新規要求として続けます。
2. 枠を1つ確保します。

   ```sql
   UPDATE event_slots SET reserved_count = reserved_count + 1
   WHERE id = $1 AND cancelled_at IS NULL AND starts_at > clock_timestamp() AND reserved_count < capacity
   RETURNING id, starts_at;
   ```

   更新直後に別の文で `clock_timestamp()` を取得し、返された `starts_at` 以降なら `slot_started` でロールバックします。`now()` はトランザクション開始時刻のため、ロック待ちを反映できません。

   0件なら開催枠を読み、`not_found`、`slot_cancelled`、`slot_started`、`slot_full` の順に判定します。どれにも当てはまらない場合（読み直すまでに席が空いた場合）も `slot_full` を返します。
3. 参加者がこの開催枠の仮確保を持っていれば `hold_exists` にします。
4. 予約を追加します。一意制約の違反は `already_reserved` です。
5. 操作履歴と応答を保存します。

失敗した場合は全体を取り消すため、新しいキーは残らず、再利用した行は期限切れの状態に戻ります。

## 仮確保の割り当て

イベント行をロックした状態で、席が空いた操作や中止と同じトランザクションで実行します。

対象は、仮確保がなく `waiting_since` から14日たっていない `reschedule_pending` の予約です。`created_at, id` の順に、次の条件を満たす開催枠を `starts_at, id` の順に試します。

- 同じイベントで、中止されていない
- 元の開催枠より後に始まり、開始まで30時間以上
- [有効な天候判定](#有効な天候判定)が `unmet` でない
- 参加者がその開催枠の有効な予約も仮確保も持っていない

```sql
UPDATE event_slots SET reserved_count = reserved_count + 1
WHERE id = $1 AND cancelled_at IS NULL AND reserved_count < capacity;
```

更新が0件なら次の候補へ進みます。1件なら更新後に `clock_timestamp()` を取得し、振替待ちが14日未満か、開始まで30時間以上あるか、同じ参加者の予約がないかを再確認します。条件を外れたら加算を戻し、待ち期限内なら次の候補を試します。条件を満たせば新しい仮確保 ID を発行し、期限を `min(確認時刻 + 48時間, starts_at - 24時間)` にします。

## 各操作

イベント行と対象の開催枠をロックした後に `clock_timestamp()` で判定時刻を取得します。承認・辞退は本人確認後、振替中でなければ `invalid_state`、仮確保がないか ID が異なれば `hold_changed`、一致しても期限以降なら `hold_expired` を返し、予約を変更しません。

中止時は対象枠を中止済みにし、その枠を振替先とする仮確保のうち判定時刻までに失効した分を先に期限切れとして処理します。元の枠と振替先を各1席減らし、`reservation.cancelled`（`hold_expired`）を記録します。残る有効な仮確保だけを選び直します。仮確保の期限切れ処理もロック後に同じ仮確保 ID と期限を再確認し、処理済みなら何もしません。

| 操作 | 条件 | 更新 |
|---|---|---|
| 中止 | 未中止で終了前（違えば `invalid_state`） | 上記の期限切れ処理後、確定予約を `reschedule_pending`（`waiting_since` は判定時刻）に変更。残る仮確保を外して減算し、割り当て |
| 承認 | `reschedule_pending` で仮確保 ID が一致し、期限前 | 元の枠を減算。予約の開催枠と `status = 'confirmed', waiting_since = NULL` を1回の UPDATE で変更。仮確保を削除 |
| 辞退 | 同上 | 予約を取消。仮確保を削除し、元の枠と振替先を減算。割り当て |
| 取消（確定予約） | 開始前 | 予約を取消して減算。割り当て |
| 取消（仮確保中） | 元の開始時刻に関係なく可能 | 辞退と同じ。本人取消の通知は送らない |
| 取消（振替待ち） | 同上 | 予約を取消し、元の枠だけ減算。通知は送らない |
| 仮確保の期限切れ | 期限が判定時刻以前 | 辞退と同じ。通知理由は `hold_expired` |
| 振替待ちの期限切れ | 仮確保がなく、判定時刻で `waiting_since` から14日以上 | 予約を取消して元の枠を減算 |
| 開催枠の追加 | 所有者による追加 | 開催枠を追加。割り当て |
| 開催条件・位置の変更 | 所有者による変更 | イベントと `assessment_reset_at` を更新。割り当て |
| 定員の変更 | 新しい定員が `reserved_count` 以上 | 定員を更新。増えたら割り当て |
| 日時の変更 | 終了前で（違えば `invalid_state`）、有効な予約も仮確保もない | 日時と `assessment_reset_at` を更新。割り当て |
| 削除 | 未中止で、予約（取消済みを含む）も仮確保もない | 開催枠を削除。イベントは全開催枠が条件を満たすときだけ削除 |

取消済みと完了の予約は `waiting_since` を NULL にします。通知の送信予定と操作履歴は、各操作と同じトランザクションで保存します。中止後も `reschedule_pending` で、新たに振替待ちになった予約にだけ `reservation.waiting` を送ります。

## 有効な天候判定

開催枠の判定のうち、`result <> 'pending'` で、`assessed_at` がイベントと開催枠の `assessment_reset_at` 以後の、最新の1件です。なければ未判定です。振替先の判断と、通知するかどうかに使います。

## 天候判定の保存

気象 API はトランザクションの外で呼びます。呼ぶ前に読んだ2つの `assessment_reset_at` と中止の有無を、保存時にイベント行をロックして読み直し、変更や開始を検出したら保存・通知・割り当てを行わず結果を捨てます。手動なら `409 invalid_state`、削除済みなら `404 not_found` を返します。

直前の有効な判定が `unmet` でなく、今回が `unmet` なら `weather.unmet` の送信予定を追加します。保存後、そのイベントの振替待ちを割り当てます。

## 通知の取り出し

通知作成時に主催者の Webhook 登録があれば `registration_id` を送信予定にコピーします。未登録なら作成しません。再登録時は URL と署名鍵と登録 ID を一緒に更新します。

起動時も通常時も、取り出しのたびに期限切れを先に確定します。

```sql
UPDATE deliveries SET status = 'failed'
WHERE status = 'pending' AND created_at <= now() - interval '24 hours';

UPDATE deliveries SET attempts = attempts + 1, next_attempt_at = now() + interval '1 minute'
WHERE id IN (
  SELECT d.id FROM deliveries d
  JOIN (
    SELECT id, row_number() OVER (PARTITION BY organizer_id ORDER BY next_attempt_at, id) AS turn
    FROM deliveries WHERE status = 'pending' AND next_attempt_at <= now()
      AND created_at > now() - interval '24 hours'
  ) q USING (id)
  WHERE d.status = 'pending' AND d.next_attempt_at <= now()
  ORDER BY q.turn, d.next_attempt_at LIMIT 10
  FOR UPDATE OF d SKIP LOCKED
)
RETURNING *;
```

コミット後、送信直前に現在の登録 ID・URL・署名鍵を一緒に読みます。登録がない、ID が違う、作成から24時間以上経過した、または `hold.created` の仮確保 ID がすでに存在しないか期限切れなら、送信せず `failed` にします。照合後は読み取った URL と鍵の組を使い、送信中の再登録で宛先を差し替えません。結果の記録は取り出したときの `attempts` と一致する `pending` 行だけに行います。

取り出した分を並行して送り（順に送ると、次の取り出しまでの1分を超えて二重送信になるためです）、結果を別のトランザクションで記録します。送信中はロックを持ちません。記録前に停止すると同じ通知が再び届くため、受け手は `id` で重複を除きます。

定期処理の1回の実行では、取り出す対象がなくなるまで、取り出し・送信・記録を繰り返します。1回の実行で10件だけ送ると、1日の上限が14,400件になり、送れないまま打ち切られる通知が出るためです。前の実行が続いている間は次を始めません。取り出しは主催者ごとに1件ずつ順に選び、応答しない URL を持つ主催者の通知が、ほかの主催者の通知を待たせないようにします。
