# 秘密情報のスキャン（Betterleaks）

API キーなどの秘密情報がリポジトリに入らないよう、[Betterleaks](https://github.com/betterleaks/betterleaks) 2.0.3 で 2 段階に確認します。

| 段階 | 対象 | 仕組み |
|---|---|---|
| ローカル | コミットに含める変更（ステージした差分） | `.githooks/pre-commit` が検出時にコミットを止める |
| CI | Pull Request と push で増えたコミット | `.github/workflows/ci.yml` の `secrets` ジョブが失敗させる |

## クローンごとの設定

Betterleaks をインストールし、フックを有効にします。`--local` なので、このリポジトリだけに適用されます。

```sh
go install github.com/betterleaks/betterleaks/v2@v2.0.3
git config --local core.hooksPath .githooks
```

## 手動で確認する

```sh
git diff --cached --no-color -U0 | betterleaks stdin --git-diff --no-banner --no-color --redact -l warn
betterleaks git . --revision=main..HEAD --no-banner --no-color --redact -l warn
```

- 検出結果の値は `--redact` で伏せられます。
- 誤検知の扱いは、見つかった内容を確認してから決めてください。秘密情報そのものは、ファイルやログに残さないでください。
