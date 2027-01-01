# 技術スタック

| 分類 | 技術 | 選定理由 |
|---|---|---|
| 言語 | Rust | 型安全性・パフォーマンス |
| Web Framework | Axum | Tokio との親和性・柔軟な設計 |
| 非同期処理 | Tokio | 並行処理 |
| データベース | PostgreSQL | トランザクション・制約 |
| DB アクセス | SQLx | SQL を直接管理できる |
| JSON | Serde | シリアライズ |
| HTTP Client | Reqwest | 外部 API 連携 |
| バリデーション | validator | 入力値検証 |
| エラー管理 | thiserror | エラーの型定義 |
| ロギング | tracing | 構造化ログ |
| API 仕様書 | utoipa | OpenAPI 生成 |
| API 操作画面 | Swagger UI | API の動作確認 |
| テスト | cargo test | 単体・統合テスト |
| モック | wiremock | 外部 API のテスト |
| 負荷試験 | k6 | パフォーマンス検証 |
| 形式検証 | Anneal | 定員判定の条件を証明で確認 |
| コンテナ | Docker / Podman | 再現可能な環境 |
| CI/CD | GitHub Actions | 自動テスト・デプロイ |
| インフラ | AWS（Terraform で管理） | 構成の再現と稼働時間に応じた費用管理 |
