# Anneal

Anneal (cargo-anneal) 関連の作業記録。技術記事化のための素材メモ。

## ローカル（macOS arm64）で検証できなかった記録

Anneal の検証ジョブで proof/Proof.lean が見つからず失敗していたため、ローカルで証明を書いて検証しようとした記録。

### 背景

- 検証対象は verification/anneal（`can_reserve`、selected_unit スコープ）
- CI は ubuntu-24.04 で cargo-anneal 0.2.0-alpha.19 を使う
- ローカルの cargo-anneal のバージョンは CI と同じ 0.2.0-alpha.19

### 全体の流れ

1. `cargo anneal verify --request verification/anneal/request.json` を実行して失敗を再現
2. `cargo anneal setup` でツールチェーンの取得を試行

### ハマりポイントと解決（記事の核）

#### 1. ダウンロード可能なツールチェーンは x86-64 Linux 専用

`cargo anneal setup` が「the downloadable alpha toolchain requires x86-64 Linux with glibc」で終了した。
原因: 取得できる alpha ツールチェーンは x86-64 Linux（glibc）のみ対応。macOS arm64 では取得できない。
解決: ローカルでは未解決のまま。CI（ubuntu-24.04）で検証し、最終的に CI で Anneal 検証が通った。ローカルで試すなら `--local-archive` でアーカイブを用意する必要がある。

#### 2. capture ツールがないと verify が先に進まない

`anneal-rustc-capture` が見つからず、capture-tool フェーズで exit 2 になった。
解決: 上記 1 と同じく、Linux 側の環境が必要。

#### 3. 補題の欠落（Unknown identifier）

proof/Proof.lean を追加して push（4e44111）したところ、CI の Lean が「Unknown identifier `evalStatement_assign_ok`」で失敗した。
原因: この補題の定義が無かった。
解決: 別プロジェクト fresh-latch で検証済みの定義を移植し、6a15415 で修正した。Anneal（run 52919220029）は成功。

#### 4. sha256 リポジトリと checkout v5 の不一致

CI の test や lint 系ジョブが checkout の段階で「couldn't find remote ref <64桁の SHA>」「mismatched algorithms: client sha1; server sha256」により失敗した。
原因: リポジトリは SHA-256 の object format。ci.yml と advisory.yml の actions/checkout@v5（commit pin）は sha1 前提だった。anneal.yml は actions/checkout@v7 で成功していた。
解決: ci.yml と advisory.yml の checkout を v7 に上げ、661e8d7 で push した。CI（run 52921779789）は全ジョブ成功。

#### 5. Betterleaks フックが PATH 上の v1 で止まる

commit 時に Betterleaks のフックが止まった。Betterleaks v2 を導入済みでも、フックが PATH 上の v1 を検出したため。
原因: PATH 上の Betterleaks が v1 だった。
解決: 導入済みの v2.0.3 を commit 時だけ PATH の先頭に置いた（`PATH="$HOME/go/bin:$PATH"`）。フックは回避していない（`--no-verify` は使わない）。

### 後片付け

- 検証に使った生成物 Cargo.lock は削除した
- sha256 リポジトリでは actions/checkout のバージョンを object format に合わせて確認する（上記 4）

### 記事化するときの切り口候補

- 形式検証ツールの対応プラットフォームを、CI のランナー選定と合わせて確認する話
- 仕様ファイル（Spec.lean）と証明ファイル（Proof.lean）を別々に管理する構成
- sha256 リポジトリでは checkout のバージョンに注意、という CI の落とし穴の話
