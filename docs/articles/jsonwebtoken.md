# jsonwebtoken

jsonwebtoken 関連の作業記録。技術記事化のための素材メモ。

## 暗号処理のバックエンドを選ぶ

HS256 の JWT を発行・検証するため、`cargo deny check` に通る構成を調べた。

### 背景

- jsonwebtoken 12.0.0、`default-features = false`
- ライセンスは許可リスト方式で、ISC を許可していない。既知の脆弱性がある依存は拒否する。

### 全体の流れ

1. `aws_lc_rs` と `rust_crypto` のどちらか一方を有効にする。どちらも有効にしないと、自前の `CryptoProvider` を登録するまで `encode` と `decode` が panic する。
2. 一時コピーでそれぞれを有効にし、`cargo deny check` の結果を比べた。

### ハマりポイントと解決

#### 1. aws_lc_rs はライセンスの検査に落ちる

`aws-lc-rs`、`aws-lc-sys`、`untrusted` が ISC を含むため拒否される。

#### 2. rust_crypto は HS256 だけでも rsa に依存する

`rsa` には RUSTSEC-2023-0071（Marvin Attack）があり、以前は修正版がなかった。
確認した結果: jsonwebtoken 12 が使う `rsa` 0.10.0 で修正済みになり、検査に通る。署名処理を自作する必要はなかった。

#### 3. 有効期限に既定で60秒の猶予がある

`Validation` の既定の `leeway` は60秒で、期限切れのトークンがしばらく通る。
解決: `leeway = 0` と `reject_tokens_expiring_in_less_than = 1` を指定し、`exp` の時刻ちょうどから拒否する。

### 記事化するときの切り口候補

- 古い脆弱性情報を前提にせず、依存の検査を実際に動かして選ぶ

### 掲載時の注意

- 実際のトークンと署名鍵を載せない
