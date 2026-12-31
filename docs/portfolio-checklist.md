# ポートフォリオとして用意するもの

## 必須

- [ ] 日本語・英語の README
- [ ] 公開 API の URL
- [ ] Swagger UI
- [ ] アーキテクチャ図
- [ ] ER 図
- [ ] 状態遷移図
- [ ] Docker によるローカル起動
- [ ] 単体テスト・統合テスト
- [ ] GitHub Actions による CI
- [ ] デモ用データ
- [ ] 1〜2分程度のデモ動画

## さらに差別化できるもの

- [ ] ADR（Architecture Decision Records）
- [ ] 負荷試験レポート
- [ ] SQL の実行計画と改善結果
- [ ] 障害発生時の動作検証
- [ ] 並行処理の整合性テスト
- [ ] 依存ライブラリの脆弱性チェック
- [ ] 運用コストの試算
- [ ] 将来的なスケーリング設計

## 残したい ADR

```text
docs/adr/
├── 001-why-rust.md
├── 002-why-axum.md
├── 003-why-postgresql.md
├── 004-concurrency-control.md
├── 005-idempotency-strategy.md
├── 006-background-job-design.md
├── 007-weather-api-failure-handling.md
└── 008-aws-low-cost-infrastructure.md
```

## 職務経歴書に書ける内容の例

> Rust・Axum・PostgreSQL を用いて、天候リスクに応じたイベント予約・自動振替 API を個人開発。トランザクションによる同時予約制御、冪等性の保証、非同期ジョブ、外部 API 障害時のフォールバックを設計・実装。GitHub Actions による CI/CD 環境を構築し、AWS 環境へのデプロイおよび負荷試験を実施。
