# pstack の取り込み元

- リポジトリ: https://github.com/cursor/plugins
- commit: 6806285baa693aa11896f68bdb1b9d12d54ff779 (pstack 0.15.51)
- 取り込んだ範囲: `harness/pstack/claude-code/` の `skills/`、`agents/`、`docs/`、`README.md`、`LICENSE`
- このリポジトリでの変更: `agents/*.md` から Cursor 用の `model` と `is_background` を削除し、`poteto-agent` の参照先に `.agents/skills/` を追加した。`antigravity.md` はこのリポジトリで追加した。
- 更新方法: 上記の範囲を新しい commit で上書きし、同じ変更を再適用する。
