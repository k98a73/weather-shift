# 予約の状態遷移

## 状態

```rust
pub enum ReservationStatus {
    Pending,
    Confirmed,
    Waitlisted,
    ReschedulePending,
    Cancelled,
    Completed,
}
```

## 遷移

```mermaid
stateDiagram-v2
    [*] --> Pending
    Pending --> Confirmed
    Pending --> Waitlisted
    Waitlisted --> Confirmed
    Confirmed --> ReschedulePending
    ReschedulePending --> Confirmed
    Confirmed --> Completed
    Pending --> Cancelled
    Waitlisted --> Cancelled
    Confirmed --> Cancelled
    ReschedulePending --> Cancelled
    Completed --> [*]
    Cancelled --> [*]
```

## 方針

- 許可されている状態遷移はドメイン層に集約します。
- Rust の `enum`・`match`・`Result` を使い、不正な遷移を防ぎます。
