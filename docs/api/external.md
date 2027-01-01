# 外部連携

## Open-Meteo（予報の取得）

`GET https://api.open-meteo.com/v1/forecast`

| パラメータ | 値 |
|---|---|
| `latitude`, `longitude` | イベントの位置 |
| `hourly` | `precipitation_probability,wind_speed_10m,temperature_2m` |
| `wind_speed_unit` | `ms` |
| `timezone` | `GMT` |
| `start_hour`, `end_hour` | 開始を正時に切り捨てた時刻と、終了を正時に切り上げた時刻 |

判定には降水確率と風速の最大値を使います。気温は参考表示だけです。使う時刻は[判定ルール](weather-risk.md#判定ルール)を参照してください。取得できないときは[判定保留](../design/external-api-resilience.md)にします。

## Webhook（主催者への通知）

| type | 出来事 | data |
|---|---|---|
| `weather.unmet` | 開催条件を満たさなくなった | `event_id`, `slot_id`, `reasons` |
| `hold.created` | 仮確保した | `reservation_id`, `hold_id`, `from_slot_id`, `to_slot_id`, `expires_at`, `participant` |
| `reservation.waiting` | 振替待ちになった | `reservation_id`, `from_slot_id`, `participant` |
| `reservation.cancelled` | 振替できずキャンセルになった | `reservation_id`, `reason`（`declined` / `hold_expired` / `waiting_expired`）, `participant` |

`participant` は `{name, email}` です。

```json
{
  "id": "01946b1e-7c00-7000-8000-000000000001",
  "type": "hold.created",
  "occurred_at": "2027-01-01T00:00:00Z",
  "data": {
    "reservation_id": "01946b1e-7c00-7000-8000-000000000002",
    "hold_id": "01946b1e-7c00-7000-8000-000000000003",
    "from_slot_id": "01946b1e-7c00-7000-8000-000000000004",
    "to_slot_id": "01946b1e-7c00-7000-8000-000000000005",
    "expires_at": "2027-01-01T06:00:00Z",
    "participant": {"name": "デモ参加者", "email": "demo@example.com"}
  }
}
```

- `POST` で JSON を送り、2xx を成功とします。
- `X-WeatherShift-Signature: t=<UNIX 秒>,v1=<16進>` を付けます。`v1` は `<t>.<本文>` の HMAC-SHA256 で、鍵は登録時に返す `secret`（32バイトの16進文字列）をデコードした値です。`t` は送信のたびに更新します。受け手は古い `t`（目安は5分超）を拒否します。
- タイムアウトは、名前解決を含めて1件10秒です。
- 再送で同じ通知が2回届くことがあるため、受け手は `id` で重複を除きます。
- 再登録前の送信予定は次の送信前に打ち切ります。送信開始済みの分は元の宛先に届くことがあります。`hold.created` は仮確保が失効・解除されたら送信しません。
- 再送と打ち切りの条件は [endpoints.md](endpoints.md#通知) を参照してください。
- Webhook を登録していない主催者には送りません。打ち切った通知を確認する API はありません。
