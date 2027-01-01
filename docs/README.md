# WeatherShift ドキュメント

天候によって開催が左右されるイベントの予約管理と、代替日程への振替を自動化する API の設計資料です。

| 関心ごと | ファイル | 内容 |
|---|---|---|
| プロダクト | [product/overview.md](product/overview.md) | 解決する課題、想定利用者、利用の流れ |
| | [product/features.md](product/features.md) | 機能と実装方針 |
| | [product/research.md](product/research.md) | 参考事例と企画の比較 |
| API | [api/endpoints.md](api/endpoints.md) | エンドポイント一覧 |
| | [api/specification.md](api/specification.md) | 入出力、権限、エラー形式 |
| | [api/weather-risk.md](api/weather-risk.md) | 天候リスク判定 API の仕様 |
| | [api/external.md](api/external.md) | Open-Meteo と Webhook の連携項目 |
| ドメイン | [GLOSSARY.md](../GLOSSARY.md) | 用語 |
| | [domain/reservation-status.md](domain/reservation-status.md) | 予約の状態と状態遷移 |
| 設計 | [design/data-model.md](design/data-model.md) | 論理データモデル（ER 図） |
| | [design/database.md](design/database.md) | テーブル定義とインデックス |
| | [design/transactions.md](design/transactions.md) | ロックの順序と各操作の更新内容 |
| | [design/security.md](design/security.md) | 認証、署名鍵、送信先の検査 |
| | [design/sequences.md](design/sequences.md) | 主要な処理の流れ |
| | [design/batch.md](design/batch.md) | 定期処理と手動実行 |
| | [design/concurrency-control.md](design/concurrency-control.md) | 同時予約の整合性 |
| | [design/idempotency.md](design/idempotency.md) | 冪等性の保証 |
| | [design/external-api-resilience.md](design/external-api-resilience.md) | 外部サービス障害への対応 |
| アーキテクチャ | [architecture/overview.md](architecture/overview.md) | モジュラーモノリスとレイヤー構成 |
| | [architecture/directory-structure.md](architecture/directory-structure.md) | ディレクトリ構成 |
| | [architecture/tech-stack.md](architecture/tech-stack.md) | 技術スタックと選定理由 |
| インフラ | [infrastructure/aws.md](infrastructure/aws.md) | AWS 構成と ALB・NAT を使わない理由 |
| | [infrastructure/cost.md](infrastructure/cost.md) | 月額費用の見込み |
| | [infrastructure/operations.md](infrastructure/operations.md) | デモ時の起動・停止、予算アラート、デプロイ |
| 品質 | [quality/testing.md](quality/testing.md) | テスト方針と負荷試験の目標 |
| | [quality/secret-scanning.md](quality/secret-scanning.md) | 秘密情報のスキャン（Betterleaks）とフックの設定 |
| 進め方 | [roadmap.md](roadmap.md) | 開発ロードマップ |
| | [release-checklist.md](release-checklist.md) | 公開前の確認項目と設計判断の記録 |
