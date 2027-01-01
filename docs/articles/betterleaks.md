# Betterleaks

Betterleaks（秘密情報スキャナー）の導入作業記録。技術記事化のための素材メモ。

## v2 への移行と CLI の違い（v1 の手順が使えなかった）

v1.10.1 の手順（`--staged` など）を v2 にそのまま流用すると、コマンドが動かないか、意図と違う結果になる。

### 背景

- 手元の Homebrew には v1.10.1 が入っていた。ブリュー上の安定版は v2.0.3。
- 参考にしたリポジトリ（fresh-latch）は v1.10.1 を `go install` で固定していた。

### 全体の流れ

1. `go install github.com/betterleaks/betterleaks/v2@v2.0.3` で v2 を入れる（`brew` の v1 は残したまま）
2. `betterleaks git --help` と `betterleaks stdin --help` で v2 のフラグを確認する
3. ステージした差分は `git diff --cached --no-color -U0 | betterleaks stdin --git-diff` で調べる
4. コミット範囲は `betterleaks git . --revision=<base>..<head>` で調べる

### ハマりポイントと解決

#### 1. `--staged` / `--pre-commit` が見つからない

v2 の `betterleaks git` には `--staged` も `--pre-commit` もない。v1 の書き方のままだと未知のフラグとしてエラーになる。
原因: v2 では git の処理が変わり、ステージ差分は stdin から読む方式になった。
解決: `git diff --cached` の出力を `betterleaks stdin --git-diff` に渡す。

#### 2. AWS 形式の検出用ダミー値が反応しない・誤って通る

AWS の公式例のキー（`...EXAMPLE` で終わるもの）は、v2 の既定設定では検出されなかった（許可リストか何かで除外されていると思われる。理由は未確認）。
また、AWS のアクセスキー ID のルールは `[A-Z2-7]` の 16 文字を要求する（base32 の文字集合）。0, 1, 8, 9 を含むダミーは検出されない。
原因: 既定ルールの正規表現と許可リスト。
解決: 検出テストには、`AKIA` の後ろに `A-Z` と `2-7` だけの 16 文字を続けた値を使う。値はリポジトリに残さない。

#### 3. 検出後の終了コード

`stdin` と `git` のどちらも、検出があると終了コード 1 を返す。検出がなければ 0 を返す。
`set -e` を付けたシェルのパイプでは、パイプの最後のコマンドの終了コードだけが見える点に注意する（zsh では `PIPESTATUS` の書き方も違う）。

#### 4. v1 が PATH の先に残る

`brew` の v1 が `/opt/homebrew/bin` にあると、`betterleaks` は v2 より先に v1 を見つける。v1 では `stdin --git-diff` が使えず、フックは原因の分かりにくいエラーで止まる。
原因: PATH の順序。
解決: フックの先頭で `betterleaks stdin --help` に `--git-diff` があるかを確認し、v2 でなければ案内を出して止める。利用者側は `~/go/bin` を PATH の先頭に置く。

### 後片付け

- テスト用のファイルと一時リポジトリは、検証後に削除する
- v1 の `betterleaks` は `brew` に残っているため、PATH で v2 を優先させる（`~/go/bin`）

### 記事化するときの切り口候補

- v1 から v2 へ移行したときの CLI の差分
- 形式チェックの正規表現に合わせたダミー値の作り方

### 掲載時の注意

- 検出された値そのものは記載しない（`--redact` で伏せる）
- 実在するキーの形式の例を載せる場合も、ダミーであることを明記する
