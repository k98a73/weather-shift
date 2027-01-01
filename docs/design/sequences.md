# 主要な処理の流れ

ロックの順序と SQL は[トランザクションとロック](transactions.md)を参照してください。網掛けの範囲は1つのトランザクションです。

## 予約

```mermaid
sequenceDiagram
    actor P as 参加者
    participant A as API
    participant D as DB
    P->>A: POST /slots/{id}/reservations
    rect rgb(128, 128, 128, 0.15)
        A->>D: キーの有効期限を確認（有効な再送は保存済み応答で終了）
        A->>D: 定員を確認して加算し、開始前か再確認
        A->>D: 予約、キー、操作履歴を保存
    end
    A-->>P: 201 予約（期限内の同一要求には保存済みの結果）
```

## 天候判定

```mermaid
sequenceDiagram
    participant T as 定期処理 / 主催者
    participant A as アプリ
    participant W as Open-Meteo
    participant D as DB
    T->>A: 判定を実行
    A->>W: 予報を取得（ロックを持たない）
    W-->>A: 予報、または失敗
    rect rgb(128, 128, 128, 0.15)
        A->>D: 開催条件、位置、日時、開始・中止の有無を再確認
        alt 判定対象のまま変更なし
            A->>D: 判定結果と操作履歴を保存し、必要なら通知予定を追加
        else 変更・対象外
            A-->>T: 結果を破棄（手動は409、削除済みは404）
        end
    end
```

## 中止と振替

```mermaid
sequenceDiagram
    actor O as 主催者
    participant A as API
    participant D as DB
    O->>A: POST /slots/{id}/cancel
    rect rgb(128, 128, 128, 0.15)
        A->>D: 開催枠を中止
        A->>D: この枠への期限切れの仮確保は予約ごと取消
        A->>D: この枠の確定予約を ReschedulePending に変更
        A->>D: この枠への有効な仮確保を解除
        A->>D: 予約順に仮確保、空きがなければ振替待ち
        A->>D: 送信予定と操作履歴を保存
    end
    A-->>O: 200 開催枠
```

## 振替の承認と辞退

```mermaid
sequenceDiagram
    actor P as 参加者
    participant A as API
    participant D as DB
    P->>A: POST /reservations/{id}/confirm または decline（hold_id 必須）
    rect rgb(128, 128, 128, 0.15)
        A->>D: ロック後に状態、仮確保 ID と期限を照合
        break 不一致または期限切れ
            A-->>P: 409（変更なし）
        end
        alt 承認
            A->>D: 元の枠を解放し、振替先で確定して waiting_since をクリア
        else 辞退
            A->>D: 予約をキャンセルし、仮確保を解放
            A->>D: 次の振替待ちを仮確保
        end
        A->>D: 必要な送信予定と操作履歴を保存
    end
    A-->>P: 200 予約
```

## 通知の送信

```mermaid
sequenceDiagram
    participant J as 定期処理
    participant D as DB
    participant O as 主催者の URL
    J->>D: 期限超過を失敗にし、送信時刻になった予定を取得
    J->>D: 登録 ID、送信期限、仮確保の有効性を再確認
    break 送信不可
        J->>D: 失敗を記録して終了
    end
    J->>O: POST（署名付き）
    O-->>J: 応答
    J->>D: 成功、次回送信日時、または失敗を記録
```
