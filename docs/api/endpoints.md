# エンドポイント一覧

ベースパスは `/api/v1` です。

## 認証

```http
POST   /api/v1/auth/register
POST   /api/v1/auth/login
POST   /api/v1/auth/refresh
```

## イベント

```http
GET    /api/v1/events
POST   /api/v1/events
GET    /api/v1/events/{id}
PATCH  /api/v1/events/{id}
DELETE /api/v1/events/{id}
```

## 予約

```http
POST   /api/v1/events/{id}/reservations
GET    /api/v1/reservations/{id}
DELETE /api/v1/reservations/{id}
GET    /api/v1/me/reservations
```

予約の作成には `Idempotency-Key` ヘッダーを付けます（[冪等性](../design/idempotency.md)）。

## 天候判定・振替

```http
GET    /api/v1/events/{id}/weather-risk
GET    /api/v1/events/{id}/alternatives
POST   /api/v1/reservations/{id}/reschedule
POST   /api/v1/reservations/{id}/confirm
```

詳細は [weather-risk.md](weather-risk.md) を参照してください。

## ヘルスチェック

```http
GET    /health
```

## API 仕様書

utoipa で OpenAPI を生成し、Swagger UI で動作を確認できるようにします。

## アクセス制御と参照操作

更新時はロールと対象の所有者を確認します。天候判定と代替日程の GET は予約を変更せず、枠も確保しません。満席や判定保留時の応答形式は OpenAPI に明記します。
