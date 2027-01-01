# 公開前のチェックリスト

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
- [ ] 同時予約から悪天候時の振替承認までを示すデモ動画（1〜2分）

## 品質と運用の確認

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
