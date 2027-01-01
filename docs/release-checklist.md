# 公開前のチェックリスト

## 必須

- [ ] 日本語・英語の README
- [ ] 公開 API の URL（デモ時だけ起動することと、停止中の確認手段（デモ動画、ローカル起動）を README に明記）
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
├── 0003-why-rust.md
├── 0004-why-axum.md
├── 0005-why-postgresql.md
├── 0006-concurrency-control.md
├── 0007-idempotency-strategy.md
├── 0008-background-job-design.md
├── 0009-weather-api-failure-handling.md
└── 0010-aws-low-cost-infrastructure.md
```
