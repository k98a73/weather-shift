# 同時予約の整合性

残り1枠のイベントに100人が同時に予約しても、定員を超えないことを保証します。

```text
残り予約枠：1

ユーザーA ──┐
ユーザーB ──┤
ユーザーC ──┼──→ Reservation API ──→ PostgreSQL
     ...    │
ユーザー100 ┘

期待する結果

予約成功      1件
予約失敗     99件
残り予約枠    0件
```

## 方式

PostgreSQL の条件付き更新で、定員の確認と加算を1つの文で行います。

```sql
UPDATE events
SET reserved_count = reserved_count + 1
WHERE id = $1
  AND reserved_count < capacity
RETURNING id;
```

- 更新できた行がなければ満席として予約を失敗させます。
- 予約レコードの作成も同じトランザクションで行います。

## 検証

並行リクエストの統合テストを書き、定員超過・重複予約が0件であることを確かめます（[テスト方針](../quality/testing.md)）。
