---
name: verify-event-writes-formally
description: 同一イベントへの PATCH・DELETE の競合を有限状態モデルで検査する。Events の更新・削除、行ロック、差分の適用、トランザクション境界を変更したときに使う。
---

# イベントの更新と削除を検証する

各コミットの結果は、成功した操作をコミット順に一度ずつ適用した結果と一致し、削除後に同じイベントの操作が成功しないこと。
これが破れると、保存した変更が消えたり、存在しないイベントを変更できたと主催者に伝えたりする。

## 実行

リポジトリのルートで実行する。CPython 3.9.6 で確認済み。標準ライブラリだけを使い、DB 接続は不要。

```sh
python3 verification/event-writes/check.py
```

終了値 0 かつ 7 行の OK が正常。現行の状態数は順に 13、11、8、46、33、21、14。幅優先探索で各組み合わせの最短の反例を表示する。番号は操作を区別する。例えば、1 が名前を読み、2 が同じ行を読み、1 が名前を更新してコミットし、2 が古い名前のまま説明を更新してコミットすると、1 の変更が消える。

## コードとの対応

照合済みコミットは `a1f01ca904c2143c7f3162a64ac30a15bfd348f030cf9fb799be6c9dee1b1528`。毎回次の差分と未追跡の関連ファイルを確認する。

```sh
git diff a1f01ca904c2143c7f3162a64ac30a15bfd348f030cf9fb799be6c9dee1b1528 -- src/application/events.rs src/application/event_slots.rs src/domain/event.rs src/infrastructure/database.rs src/infrastructure/database/ migrations/
```

- `src/application/events.rs` の `Events::update` と `Events::delete` は同じトランザクション内で `lock_owned_event`、書き込み、監査ログ、コミットの順に進む。`Events::delete` は `lock_owned_event` の後に開催枠もロックして削除する。`src/application/event_slots.rs` の追加・変更・削除も `lock_owned_event` を呼ぶが、イベント行は書き換えない。どちらもイベント行の値に影響しないため省略する。
- read は `src/infrastructure/database/events.rs` の `Transaction::lock_event` が返る時点。READ COMMITTED を仮定し、FOR NO KEY UPDATE の待機中は遷移できない。先行コミット後の行を読み、行がなければ NotFound で終了する。
- write は同ファイルの `update_event` または `delete_event` の実行。更新値は読んだ行に `src/domain/event.rs` の `EventDetails::apply` と `Change::or_keep` を適用した全列分。ローカル計算は他の操作から見えない。SQL の影響行数が 0 でも処理は続く。
- commit は `src/infrastructure/database.rs` の `MigratedDatabase::begin` で始めた処理が `Transaction::commit` で確定し、行ロックを解放する時点。監査ログの挿入は成功すると仮定し、イベント行に影響しないため省略する。

自動で読むのは lock_event の SQL のロック句だけ。ほかの対応は差分から確認する。既存の 1 行、同じ主催者の 2〜3 操作、異なる列（名前・説明・緯度）への各 1 回の更新と削除を扱う。値は変更済みの列の集合で表す。同じ列への上書き、再作成、認可、通信障害、ロールバック、待ち時間、DB 自体の実装は対象外。

## 失敗時と更新時

SQL の抽出エラーや探索の途中停止は検査未完了。反例は上の対応に沿って実行可能か確認し、使い捨て PostgreSQL で `tests/api/events.rs` の `concurrent_changes_are_not_lost` と照合する。実行可能なら手順と消えた列または誤った成功を報告し、条件を緩めない。実装とモデルがずれた場合は /maintain-formal-verification-skill で対応を更新する。

変更後は作業コピーで lock_event の FOR NO KEY UPDATE を外し、同じコマンドで「更新消失」と「削除済みのイベントで成功」の両方を確認する。コピーを破棄して元のコードで再実行する。新しいコミットで対応を確認できてから、照合済みコミットと diff の起点を一緒に進める。
