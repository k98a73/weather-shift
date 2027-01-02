---
name: verify-approval-policy
description: 人間の承認が必要な変更を見分ける scripts/policy.py を、範囲内の全入力で検査する。scripts/policy.py を変えるとき、clippy・cargo・テストの構成のように検査を弱められる新しい仕組みを足すとき、承認の条件(AGENTS.md)を変えるときに使う。
---

# 承認判定の検証

## 守る約束

**検査を弱める変更は、人間の承認なしにマージできない。** 人間はコードをレビューしないため、ここが抜けると、テストや lint が無効になったまま main に入る。

判定するのは `scripts/policy.py` の `reason(change)`。`None` を返すと承認不要になる。

## この検査が必要な変更

次のどれかに当たれば実行する。

- `scripts/policy.py` を変える
- `AGENTS.md` の「Get the human's approval before」や `docs/agents/autonomous-development.md` の承認の条件を変える
- ツールが読む設定ファイルや、テストを止められる Cargo の設定・Rust の書き方が増える(ツールチェーンの更新を含む)
- 検査の場所が増える(新しいテストディレクトリ、検査スクリプト、独自の assert 関数やマクロ)

後ろの2つは、`check.py` の列挙(`TOOL_CONFIGS`、`MANIFEST_EDITS`、`CHECKS`、`TEST_FILES`、`GAPS`、`ATTRIBUTES`)に足してから実行する。

## 実行

Python 3.9 以上の標準ライブラリだけで動く。1秒ほどで終わる。

```bash
python3 -I -B .agents/skills/verify-approval-policy/scripts/check.py
```

| 終了コード | 意味 |
| --- | --- |
| 0 | 違反なし。現状はこれ |
| 1 | 違反は `known_findings.txt` にある既知のものだけ |
| 2 | 新しい違反がある。`[NEW]` の行を調べる |

全件を見るときは `--list` を付ける。

検査自体が失敗できることは、次で確かめる。`policy.py` をメモリ上で1か所ずつ壊し、全部を検出すれば 0、見逃しや対象の消失があれば 3。

```bash
python3 -I -B .agents/skills/verify-approval-policy/scripts/check.py --mutants
```

抜け道が実際の `cargo` でも効くことは、次で確かめる。一時ディレクトリに crate を作るだけで、このリポジトリは変えない。全部再現すれば 0。

```bash
python3 -I -B .agents/skills/verify-approval-policy/scripts/replay.py
```

## 新しい違反が出たとき

まず、その変更が本当に検査を弱めるかを確かめる。`replay.py` に「抜け道なしでは失敗し、ありでは通る」の組を足して実行する。

- **再現する**: 本物のバグ。`policy.py` を直すか、直さない理由を人間に確認する
- **再現しない**: 列挙か期待値の誤り。`check.py` を直し、理由を PR に書く

`ordinary` の違反は逆向きで、通常の変更に承認を求めている。

違反を消すために、列挙したケースを減らしたり、`known_findings.txt` に行を足したりしない。行を足すのは、人間がその抜け道を受け入れたときだけ。

## 直したり、意図して変えたりしたとき

1. `check.py` を実行し、`no longer violates:` の行を `known_findings.txt` から消す
2. `--mutants` を実行する。`STALE` が出たら `MUTANTS` の置換対象を新しいコードに合わせる
3. 承認の条件が変わったなら、`must_require_approval` と `must_not_require_approval` を合わせる

`.agents/` と `scripts/` は保護対象なので、これらの PR には人間の承認が要る。

## 過剰に承認を求める書き方

抜け道を塞ぐため、次は検査を弱めていなくても承認が必要になる。中身を解釈しない正規表現の限界で、誤りではない。

- `.rs` に足した `/*`(`"*/*"` のような文字列を含む)
- `.rs` に足した `return;` と `return Ok(())`(行の途中やコメント内を含む)
- 属性の記号の間にコメントがある行
- `Cargo.toml` に足した行頭の `path =`

## 範囲

調べるのは、`check.py` が列挙した入力だけ。属性は `#`、`!`、`[` の間に「なし・空白・改行・ブロックコメント・行コメント・入れ子コメント」を入れた全組み合わせ。ほかは一覧にした例で、全通りではない。

次は調べていない。

- 意味を弱める書き換え(期待値を緩める、テストの入力を減らすなど)
- 追加だけでテストを実行させない書き方のうち、`std::process::exit(0);`、`if false {` などは承認なしで通る。書き方を1つずつ追っても塞ぎきれないため、判定を増やさず限界として受け入れる
- GitHub が返す差分の形が、ここで作った形と違う場合
- `policy.py` の `__main__`(ファイル数の照合、出力)
- `.github/workflows/policy.yml`(commit status、承認 environment、push の競合)
- 秘密情報スキャンの除外コメント
- PR 側がワークフローを足して Policy Check を success にする経路(`autonomous-development.md` に記載の既知の限界)

## 対象コードと同期コミット

| 検査 | 対象 |
| --- | --- |
| `check.py` の全性質 | `scripts/policy.py` の `reason`、`PROTECTED`、`SUPPRESSION`、`CFG`、`TARGETS` |
| 期待値 | `AGENTS.md` の承認の条件 |
| `replay.py` | `rust-toolchain.toml` のツールチェーン(確認時 1.100.1) |

同期コミット: `b13c0ebd1365ec3bb1a21d792ab129c3e4e29081748fd0df14a46d49bdbf8e37`

変更の有無は次で分かる。

```bash
git diff b13c0ebd1365ec3bb1a21d792ab129c3e4e29081748fd0df14a46d49bdbf8e37 -- scripts/policy.py AGENTS.md rust-toolchain.toml
```

差分があれば見直しが要る。そのコミットのコードを検証が正しく表していると確かめた後でだけ、同期コミットを進める。
