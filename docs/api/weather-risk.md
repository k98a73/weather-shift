# 天候リスク判定 API

```http
GET /api/v1/events/123/weather-risk
```

## レスポンス例

```json
{
  "event_id": 123,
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
      "event_id": 124,
      "available_slots": 12,
      "risk_level": "low"
    }
  ]
}
```

## 判定ルール

- 判定には主催者が設定したルール（降水確率・風速などのしきい値）を使います。
- 天候を取得できない場合は判定保留にし、誤った自動キャンセルを防ぎます（[外部サービス障害への対応](../design/external-api-resilience.md)）。

## 天候データ

- 初期段階ではモックデータを使い、有料の AI API や気象 API は使いません。
- 実際の気象データを使う場合は [Open-Meteo](https://open-meteo.com/) が候補です。利用目的と無料ライセンスの適合を確認してから導入します。
