---
name: verify-weather-shift
description: WeatherShift（Rust/Axum + PostgreSQL の HTTP API）を実際に起動して HTTP で操作し、挙動の証拠を残す。エンドポイント、エラー応答、起動やマイグレーション、Swagger UI を変えたときや、動作確認を求められたときに使う。
---

# WeatherShift の動作確認

利用者が触るのは HTTP API と、そのドキュメントの Swagger UI。CLI やバックグラウンドジョブはまだない。機能ごとの手順は [features/](features/README.md) にある。

ヘルパーは `.agents/skills/verify-weather-shift/scripts/verify-app.sh`。以下では `$V` と書く。シェルの変数は次の呼び出しに残らないので、毎回フルパスで呼ぶ。

## 前提

- `cargo` と `curl`、`python3`
- PostgreSQL 18 のバイナリ。既定は `/opt/homebrew/opt/postgresql@18/bin`（`brew install postgresql@18`）。別の場所なら `launch` 時に `PG_BIN` で指定する。以降のコマンドは起動時に保存したパスを使う。
- root 以外の利用者。PostgreSQL は root では起動しない。root しかいないコンテナでは、`$V` の呼び出しごとに `unshare --user --map-user=1000` を前に付ける。

Docker は要らない。`compose.yaml` と `Dockerfile` の経路はこのスキルでは確認しない。

## Launch

```bash
DEMO_MODE=false $V launch
```

通常の動作確認では、シェルの設定にかかわらず新規登録できるように `DEMO_MODE=false` を指定する。公開デモの登録制限は[登録とログイン](features/auth.md)の手順で確認する。

ビルドし、使い捨ての PostgreSQL クラスタ（空のデータディレクトリ、空きポート）を作り、アプリを空きポートで起動する。マイグレーションはアプリが起動時に実行する。成功すると次の 3 行を出す。以降のコマンドには `run` の値を渡す。

```text
run=20270101-170000-12345
url=http://127.0.0.1:54321
evidence=<repo>/target/verification/<run>/evidence
```

アプリのログに `listening address=` が出た時点で準備完了。失敗したときは自分で後始末して、理由を stderr に出す。

起動ごとにポートとデータディレクトリが分かれるので、複数の run を並行できる。ポート 8080 や 5432 で動いている利用者のインスタンスには触れない。

## Doctor

```bash
$V doctor <run>
```

読み取りだけを行う。次をすべて満たすと `ok:` を出す。

- アプリと PostgreSQL が動いている
- そのポートを待ち受けているのがこの run のアプリである
- 起動後にソースが変わっていない
- `/health` が 200 を返す

おかしいと思ったら最初に実行する。`db-stop` や `app-stop` の後は失敗するのが正しい。

## Drive

```bash
$V req <run> <name> <METHOD> <path> [json]
```

実際の HTTP リクエストを送り、リクエスト行と JSON の本文、応答のステータス、ヘッダー、本文を `evidence/<name>.http` に保存して表示する。`<name>` は機能 ID を付けて、`health-up` のようにする。

認証が必要な操作では、環境変数 `WEATHER_SHIFT_TOKEN` にログインで得た `access_token` を入れて呼ぶ。証拠では `Authorization` ヘッダーのトークンを伏せる。リクエストと応答の本文には入力したパスワードやログインで得たトークンが残るため、架空のデータを使い、共有前に該当箇所を伏せる。

| コマンド | 用途 |
| --- | --- |
| `$V url <run>` | ベース URL |
| `$V db-stop <run>` / `$V db-start <run>` | DB 障害を起こして戻す |
| `$V app-stop <run>` | SIGTERM で停止する（ECS や compose と同じ） |

Swagger UI の見た目を確認するときは、Browser ペインで `<url>/swagger-ui` を開く。

## Evidence

証拠は `target/verification/<run>/evidence/` に置く。`cleanup` の後も残る（`cargo clean` では消える）。

- `build.txt`: 確認したコミットと未コミットの変更
- `app.log`、`postgres.log`
- `<name>.http`: 操作と結果

証明の基準:

- 起動した実バイナリに HTTP で操作する。`tests/` や関数の直接呼び出しは証拠にしない。
- 操作の前後を残す。障害なら「正常 → 障害 → 復旧」の 3 件。
- 副作用は別の経路でも確かめる。マイグレーションなら `psql` で `_sqlx_migrations` を読む（手順は [features/startup.md](features/startup.md)）。
- PostgreSQL をモックに置き換えない。

## Cleanup

```bash
$V cleanup <run>
```

この run が起動したアプリと PostgreSQL だけを止め、`state/` を削除する。プロセス名で kill しない。動作確認に失敗した場合も実行する。PostgreSQL の状態確認や停止に失敗すると、`state/` を残して異常終了する。
