# WeatherShift

[![CI](https://github.com/k98a73/weather-shift/actions/workflows/ci.yml/badge.svg)](https://github.com/k98a73/weather-shift/actions/workflows/ci.yml)

**天候によって開催が左右されるイベントの予約管理と、代替日程への振替を自動化する API です。**

キャンプ場、フットサルコート、観光ツアーなどの屋外イベントでは、雨天中止のたびに予約者への連絡、振替日程の調整、定員管理が発生します。この一連の作業を API で扱います。

| | |
|---|---|
| 技術 | Rust / Axum / PostgreSQL / AWS (Terraform) |
| 設計の主眼 | 同時実行制御、冪等性、外部サービス障害への対応 |
| 開発体制 | 個人開発 |
| 現在の状況 | **設計が完了し、API の土台、認証（登録・ログイン）、イベントと開催枠の管理を実装**しました。予約などの業務機能は実装前です（[ロードマップ](#ロードマップ)） |

## 主な機能（予定）

- **予約管理**: イベントと開催枠の登録、定員内での予約と取消
- **天候判定**: 開始 72 時間以内の開催枠を、[Open-Meteo](https://open-meteo.com/) の予報で判定
- **自動振替**: 主催者が中止を確定すると、直近の空き枠を元の予約順に仮確保し、参加者が承認
- **通知**: 主催者が登録した URL へ Webhook を送信
- **認証・権限**: JWT 認証と、主催者・参加者のロール管理
- **操作履歴**: 操作者と判定の根拠を記録

## 利用の流れ

```mermaid
flowchart LR
    A[予約] --> B[天候判定]
    B -->|条件を満たす| C[開催]
    B -->|条件を満たさない| D[主催者に通知]
    D -->|続行| C
    D -->|中止を確定| E[振替先を仮確保]
    E -->|参加者が承認| F[振替先で確定]
    E -->|辞退・期限切れ| G[キャンセル]
```

空きがない場合の「振替待ち」を含む詳しいルールは、[プロダクト概要](docs/product/overview.md)を参照してください。

## ローカルで起動

Docker が必要です。

```bash
docker compose up --build
```

アプリは起動時にマイグレーションを実行します。起動には、環境変数 `DATABASE_URL` と `JWT_SECRET`（JWT の署名鍵、32 バイト以上）が必要です。compose ではローカル専用の値を設定しています。

公開デモでは起動時に `DEMO_MODE=true` を指定してください。新規登録は `403 demo_restricted` を返し、既存の利用者はログインできます。未設定または `false` の場合は新規登録できます。

- Swagger UI: <http://127.0.0.1:8080/swagger-ui>
- ヘルスチェック: <http://127.0.0.1:8080/health>

統合テストは実際の PostgreSQL を使います。テストごとに使い捨ての DB を作り、終わると削除します。

```bash
docker compose up -d --wait db
export DATABASE_URL=postgres://postgres@127.0.0.1:5432/postgres
cargo test
```

## 設計上の工夫

| 課題 | 方針 | 詳細 |
|---|---|---|
| 残り 1 席に予約が集中する | 定員の確認と加算を、PostgreSQL の条件付き `UPDATE` 1 文で行う | [同時予約の整合性](docs/design/concurrency-control.md) |
| タイムアウト後の再送で予約が重複する | `Idempotency-Key` と処理結果を、予約と同じトランザクションで保存する | [冪等性](docs/design/idempotency.md) |
| 気象 API が停止する | タイムアウトと再試行を設け、取得できなければ判定保留にして自動キャンセルを防ぐ | [障害対応](docs/design/external-api-resilience.md) |
| 通知の送信に失敗する | 送信予定を業務データと同じトランザクションで保存し、24 時間まで再送する | [トランザクション](docs/design/transactions.md) |
| 天候判定だけで中止すると誤りが起こる | 判定はシステム、中止の確定は主催者が行う | [ADR-0001](docs/adr/0001-organizer-confirms-cancellation.md) |

## 技術スタック

| 分類 | 技術 |
|---|---|
| 言語・フレームワーク | Rust、Axum、Tokio |
| データベース | PostgreSQL、SQLx |
| API 仕様 | utoipa (OpenAPI)、Swagger UI |
| テスト | cargo test、wiremock、k6 |
| 形式検証 | Anneal |
| インフラ | AWS、Terraform、Docker |
| CI/CD | GitHub Actions |

選定理由は[技術スタック](docs/architecture/tech-stack.md)にまとめています。

## アーキテクチャ

モジュラーモノリスを採用し、Presentation、Application、Domain、Infrastructure の層に分けます。Redis や Kafka は導入せず、PostgreSQL を予約管理とジョブ管理の両方に使います（[詳細](docs/architecture/overview.md)）。

インフラは、費用を抑えるために ALB と NAT Gateway を使わない構成にします（[理由](docs/infrastructure/aws.md)、[費用の見積もり](docs/infrastructure/cost.md)）。

![AWS 構成図](docs/infrastructure/aws.svg)

## 品質への取り組み

導入済み:

- GitHub Actions で、フォーマット、Lint、テスト、依存ライブラリの検査、秘密情報のスキャンを実行
- 定員判定の条件を表す関数を、[Anneal](verification/anneal) で形式検証（アプリのコードや SQL とは未接続）

実装とあわせて進めるもの（[テスト方針](docs/quality/testing.md)）:

- PostgreSQL を使った並行リクエストの統合テスト
- k6 による負荷試験（目標: 同時予約 100 件で定員超過・重複予約 0 件）

## ロードマップ

- [x] 要件定義・設計
- [ ] 第 1 段階: 認証、イベント・開催枠管理、予約、排他制御、冪等性、公開
- [ ] 第 2 段階: 天候判定、振替、Webhook、負荷試験

詳しくは[開発ロードマップ](docs/roadmap.md)を参照してください。

## ドキュメント

| 知りたいこと | 資料 |
|---|---|
| 全体の索引 | [docs/README.md](docs/README.md) |
| API の仕様 | [エンドポイント](docs/api/endpoints.md)、[入出力とエラー](docs/api/specification.md) |
| データ構造 | [ER 図](docs/design/data-model.md)、[テーブル定義](docs/design/database.md) |
| 状態遷移 | [予約の状態](docs/domain/reservation-status.md) |
| 用語 | [GLOSSARY.md](GLOSSARY.md) |

## ライセンス

[MIT License](LICENSE)
