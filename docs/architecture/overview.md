# アーキテクチャ

モジュラーモノリスを採用します。

```mermaid
flowchart TB
    Client[Swagger UI / Client]

    subgraph Rust["Rust / Axum"]
        API[Presentation Layer]
        APP[Application Layer]
        DOMAIN[Domain Layer]
        INFRA[Infrastructure Layer]
        JOB[Background Jobs]

        API --> APP
        APP --> DOMAIN
        APP --> INFRA
        JOB --> APP
    end

    Client --> API
    INFRA --> DB[(PostgreSQL)]
    INFRA --> Weather[Weather API]
    INFRA --> Webhook[Webhook]
```

## 方針

- 初期段階では Redis、Kafka、Kubernetes、マイクロサービスは導入しません。
- PostgreSQL を予約管理とジョブ管理の両方に使い、構成をシンプルに保ちます。
- 定期処理（天候判定・振替）は手動でも実行できるようにし、処理漏れを回復できる設計にします。

## レイヤーの責務

HTTP 層で入力と認証情報を確認し、アプリケーション層で処理順とトランザクション境界を管理します。予約の状態遷移と天候判定はドメイン層に置き、DB や気象 API を使わずに検証できるようにします。
