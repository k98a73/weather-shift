# WeatherShift の確認マップ

利用者から見える挙動の確認手順の正本。予約などの業務機能はまだ実装されていない。実装したら、機能ごとのファイルをここに足す。

## 共通の前提

- `.agents/skills/verify-weather-shift/scripts/verify-app.sh`（以下 `$V`）で `launch` し、`doctor` が `ok:` を返すこと。
- `<run>` は `launch` が出した値。
- 自分が起動したインスタンス以外は操作しない。

## 操作の決まり

- HTTP は `$V req <run> <name> <METHOD> <path> [json]` で送る。`<name>` は機能 ID にする。
- `db-stop` した run は、確認が終わったら `db-start` で戻す。

## 報告

- 到達できなかった経路は、試したコマンドと満たせなかった前提を書く。
- 確認していない経路を、別の経路で確認済みとして扱わない。

## 機能

- [登録とログイン](auth.md): 利用者の登録、JWT の発行、入力エラー
- [イベント](events.md): 作成、一覧、取得、変更、削除と、操作履歴
- [開催枠](slots.md): 追加、一覧、取得、変更、削除と残席数、開催枠があるイベントの削除
- [ヘルスチェック](health.md): 正常時の 200 と、DB 障害時の 503
- [起動と停止](startup.md): マイグレーション、起動失敗、SIGTERM
- [API ドキュメント](api-docs.md): Swagger UI と OpenAPI 文書
- [エラー応答](errors.md): 404 と 405 の problem details
