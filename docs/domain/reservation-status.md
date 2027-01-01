# 予約の状態遷移

## 状態

```rust
pub enum ReservationStatus {
    Confirmed,
    ReschedulePending,
    Cancelled,
    Completed,
}
```

## 遷移

```mermaid
stateDiagram-v2
    [*] --> Confirmed
    Confirmed --> ReschedulePending: 中止
    ReschedulePending --> Confirmed: 振替を承認
    Confirmed --> Completed
    Confirmed --> Cancelled
    ReschedulePending --> Cancelled: 辞退・期限切れ・本人の取消
    Completed --> [*]
    Cancelled --> [*]
```

## 遷移の条件

- `Confirmed → Completed`: 開催枠の終了時刻を過ぎたら、定期処理で遷移します。
- 本人の取消（`Confirmed` から）: 開始前に限ります。`ReschedulePending` では元の開始時刻を過ぎても取り消せます。
- 振替の承認・辞退には現在の仮確保の ID が必要です。期限以降は振替先が中止されても再割り当てせず、期限切れで取消になります。

## 方針

- 許可されている状態遷移はドメイン層に集約します。
- Rust の `enum`・`match`・`Result` を使い、不正な遷移を防ぎます。

## 振替待ちと仮確保

中止された予約は `ReschedulePending` になります。仮確保の有無は予約状態と別に管理し、仮確保がない状態が振替待ちです。[定員の扱い](../design/concurrency-control.md)も参照してください。

新規予約の空席待ちは後回しのため、`Waitlisted` と確定前の `Pending` は持ちません。
