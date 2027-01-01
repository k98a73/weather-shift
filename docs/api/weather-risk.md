# 天候リスク判定 API

```http
GET  /api/v1/slots/{id}/weather-risk   # 保存済みの最新の判定を返す
POST /api/v1/slots/{id}/weather-risk   # 主催者がいま判定する
```

## レスポンス例

```json
{
  "slot_id": "01946b1e-7c00-7000-8000-000000000001",
  "event_id": "01946b1e-7c00-7000-8000-000000000002",
  "assessed_at": "2027-01-01T00:00:00Z",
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
      "slot_id": "01946b1e-7c00-7000-8000-000000000003",
      "starts_at": "2027-01-08T01:00:00Z",
      "available_slots": 12,
      "risk_level": "low"
    }
  ]
}
```

| 状況 | `risk_level` | `recommendation` |
|---|---|---|
| 開催条件を満たす | `low` | `proceed` |
| 満たさない | `high` | `reschedule` |
| 判定保留、未判定、対象外 | `null` | `null` |

## 判定ルール

- 主催者はイベントに、降水確率と風速の上限値を設定します。片方だけでも設定できます。開催条件がないイベントは自動判定しません。
- 開催時間にかかる1時間ごとの予報の最大値で判定し、上限を超えたら満たさないとします（上限と同じ値は満たします）。開始は正時に切り捨て、終了は正時に切り上げます。降水確率は直前1時間の値のため、切り捨てた開始の次の正時から切り上げた終了まで、風速と気温は切り捨てた開始から切り上げた終了までを使います。
- 場所はイベントに緯度・経度で登録します（場所名は任意）。
- 天候を取得できない場合は判定保留にし、誤った自動キャンセルを防ぎます（[外部サービス障害への対応](../design/external-api-resilience.md)）。

開始72時間以内の開催枠は3時間ごとに判定し、主催者は手動でも判定できます。停止中に漏れた判定は起動後に実行します。判定だけでは中止にならず、判定結果が「満たす」または未判定から「満たさない」に変わったときに主催者へ通知します。回復したあとに再び悪化した場合も通知します。判定保留をはさんだだけでは再通知しません。開催条件、位置、開催枠の日時を変えると、それより前の判定は未判定として扱います。

## 天候データ

- 実データは [Open-Meteo](https://open-meteo.com/) から取得し、テストとデモは固定のモックデータに切り替えます。利用目的と無料ライセンスの適合を確認してから導入します。
- 有料の AI API や気象 API は使いません。
