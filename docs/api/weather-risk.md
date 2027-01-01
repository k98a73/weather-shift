# 天候リスク判定 API

```http
GET /api/v1/slots/123/weather-risk
```

## レスポンス例

```json
{
  "slot_id": 123,
  "event_id": 10,
  "event_name": "Outdoor Music Festival",
  "weather": {
    "precipitation_probability": 85,
    "wind_speed_mps": 12.5,
    "temperature_celsius": 18.2
  },
  "risk_level": "high",
  "recommendation": "reschedule",
  "reasons": [
    "precipitation_threshold_exceeded",
    "wind_speed_threshold_exceeded"
  ],
  "alternatives": [
    {
      "slot_id": 124,
      "available_slots": 12,
      "risk_level": "low"
    }
  ]
}
```

## 判定ルール

- 判定には主催者が設定したルール（降水確率・風速などのしきい値）を使います。
- 天候を取得できない場合は判定保留にし、誤った自動キャンセルを防ぎます（[外部サービス障害への対応](../design/external-api-resilience.md)）。

開始72時間以内の開催枠は定期的に判定し、主催者は手動でも判定できます。停止中に漏れた判定は起動後に実行します。判定だけでは中止にならず、条件を満たさないときは主催者に通知します。

## 天候データ

- 実データは [Open-Meteo](https://open-meteo.com/) から取得し、テストとデモは固定のモックデータに切り替えます。利用目的と無料ライセンスの適合を確認してから導入します。
- 有料の AI API や気象 API は使いません。
