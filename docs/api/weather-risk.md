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
  "assessment_status": "unmet",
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
      "risk_level": null
    }
  ]
}
```

| 状況 | `assessment_status` | `risk_level` | `recommendation` | `assessed_at` | `weather` |
|---|---|---|---|---|---|
| 開催条件を満たす | `met` | `low` | `proceed` | 判定日時 | 取得値 |
| 満たさない | `unmet` | `high` | `reschedule` | 判定日時 | 取得値 |
| 取得失敗・時間切れ | `pending` | `null` | `null` | 判定日時 | `null` |
| 対象だが記録なし | `unassessed` | `null` | `null` | `null` | `null` |
| 判定対象外 | `not_applicable` | `null` | `null` | `null` | `null` |

GET は開催条件がない、開始まで72時間を超える、開始済み、中止済みのいずれかなら対象外です。それ以外は条件・位置・日時の変更以降の最新記録を返します。`reasons` は `unmet` 以外では空配列です。候補の選定と候補内の `risk_level` には[保留を除く最新の有効な判定](../design/transactions.md#有効な天候判定)を使います。有効な判定がなければ候補のリスクは `null` です。

手動判定中に条件・位置・日時が変わった場合や、開始・中止された場合は結果を破棄し、`409 invalid_state` を返します。開催枠とイベントを再取得し、対象なら再判定できます。削除済みなら `404 not_found` です。

## 判定ルール

- 主催者はイベントに、降水確率と風速の上限値を設定します。片方だけでも設定できます。開催条件がないイベントは自動判定しません。
- 開催時間にかかる1時間ごとの予報の最大値で判定し、上限を超えたら満たさないとします（上限と同じ値は満たします）。開始は正時に切り捨て、終了は正時に切り上げます。降水確率は直前1時間の値のため、切り捨てた開始の次の正時から切り上げた終了まで、風速と気温は切り捨てた開始から切り上げた終了までを使います。
- 場所はイベントに緯度・経度で登録します（場所名は任意）。
- 天候を取得できない場合は判定保留にし、誤った自動キャンセルを防ぎます（[外部サービス障害への対応](../design/external-api-resilience.md)）。

判定対象の開催枠は3時間ごとに判定し、主催者は手動でも判定できます。停止中に漏れた判定は起動後に実行します。判定だけでは中止にならず、判定結果が「満たす」または未判定から「満たさない」に変わったときに主催者へ通知します。回復したあとに再び悪化した場合も通知します。判定保留をはさんだだけでは再通知しません。開催条件、位置、開催枠の日時を変えると、それより前の判定は未判定として扱います。

## 天候データ

- 実データは [Open-Meteo](https://open-meteo.com/) から取得し、テストとデモは固定のモックデータに切り替えます。利用目的と無料ライセンスの適合を確認してから導入します。
- 有料の AI API や気象 API は使いません。
