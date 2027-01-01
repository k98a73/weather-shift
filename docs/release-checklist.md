# 公開前のチェックリスト

## 両段階の公開前に必須

- [ ] 日本語・英語の README
- [ ] 公開 API の URL（デモ時だけ起動することと、停止中の確認手段（デモ動画、ローカル起動）を README に明記）
- [ ] Swagger UI
- [ ] アーキテクチャ図
- [ ] ER 図
- [ ] 状態遷移図
- [ ] Docker によるローカル起動
- [ ] 単体テスト・統合テスト
- [ ] GitHub Actions による CI
- [ ] 架空の利用者でログインでき、公開デモの新規登録は 403
- [ ] [デプロイと復旧手順](infrastructure/operations.md#デプロイ)を確認し、対象リビジョンで起動後に DB 疎通を含む `/health` が 200

## 第1段階で必須

- [ ] 同時予約と同一キーでの再送を示すデモ動画
- [ ] 同時予約・冪等性キーの期限境界・ロック待ちの[統合テスト](quality/testing.md#検証シナリオ)に合格

## 第2段階で必須

- [ ] 第1段階の統合テストに引き続き合格
- [ ] 振替先の変更・期限競合・天候判定の時間切れ・通知の再送と再起動を検証
- [ ] 公開デモではテスト用の通知先を使用し、Webhook の登録・変更は 403
- [ ] 同時予約から悪天候時の振替承認までを示すデモ動画（1〜2分）

## 第2段階の品質と運用の確認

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
