# エンドポイント一覧

ベースパスは `/api/v1` です。項目、権限、応答は [API 入出力仕様](specification.md)を参照してください。

## 認証

```http
POST   /api/v1/auth/register
POST   /api/v1/auth/login
```

## イベントと開催枠

```http
GET    /api/v1/events
POST   /api/v1/events
GET    /api/v1/events/{id}
PATCH  /api/v1/events/{id}
DELETE /api/v1/events/{id}
GET    /api/v1/events/{id}/slots
POST   /api/v1/events/{id}/slots
GET    /api/v1/slots/{id}
PATCH  /api/v1/slots/{id}
DELETE /api/v1/slots/{id}
```

## 予約

```http
POST   /api/v1/slots/{id}/reservations
GET    /api/v1/reservations/{id}
DELETE /api/v1/reservations/{id}
GET    /api/v1/me/reservations
GET    /api/v1/slots/{id}/reservations
```

`GET /slots/{id}/reservations` は開催枠の主催者だけが使え、予約者の名前とメールを返します。

予約の作成には `Idempotency-Key` ヘッダーを付けます（[冪等性](../design/idempotency.md)）。

## 天候判定・中止・振替

```http
GET    /api/v1/slots/{id}/weather-risk
POST   /api/v1/slots/{id}/weather-risk
GET    /api/v1/slots/{id}/alternatives
POST   /api/v1/slots/{id}/cancel
POST   /api/v1/reservations/{id}/confirm
POST   /api/v1/reservations/{id}/decline
```

`cancel` は主催者による中止の確定です。`confirm` と `decline` は参加者による振替の承認と辞退です。詳細は [weather-risk.md](weather-risk.md) を参照してください。

## 通知

```http
PUT    /api/v1/me/webhook
```

主催者が通知先の URL を登録します。再登録前の通知は新しい送信先へ転送しません。

- 登録できるのは https（443番ポート）の公開アドレスだけです。内部ネットワーク宛ては拒否します。
- URL の登録時に署名鍵を発行し、[時刻付きの HMAC 署名](external.md#webhook主催者への通知)を付けて送ります。
- 送信に失敗した場合は1分から倍にする間隔（最大1時間）で再送し、作成から24時間で打ち切って失敗を記録します。

## ヘルスチェック

```http
GET    /health
```

## API 仕様書

utoipa で OpenAPI を生成し、Swagger UI で動作を確認できるようにします。

## アクセス制御と参照操作

公開デモでは新規登録と Webhook の登録・変更を停止します。ローカルでは登録時に主催者か参加者のどちらかを選びます。イベント、開催枠、天候判定、代替日程の GET は認証なしで使え、登録、ログイン、ヘルスチェックも認証不要です。そのほかは認証が必要です。更新時はロールと対象の所有者を確認します。天候判定と代替日程の GET は予約を変更せず、枠も確保しません。満席や判定保留時の応答形式は OpenAPI に明記します。
