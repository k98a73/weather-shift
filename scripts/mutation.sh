#!/usr/bin/env bash
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
model=verification/anneal/src/lib.rs
sed 's/^    reserved_count < capacity$/    reserved_count <= capacity/' "$model" > "$tmp/model.rs"
if cmp -s "$model" "$tmp/model.rs"; then
    echo '定員判定の変更に合わせて変異の対象を更新してください。' >&2
    exit 1
fi
rustc --edition 2024 --test "$tmp/model.rs" -o "$tmp/mutant"
if "$tmp/mutant" --exact tests::rejects_when_no_slot_is_left > "$tmp/result"; then
    echo '定員ちょうどの予約を許可する誤りを検出できません。' >&2
    exit 1
fi
grep -F 'tests::rejects_when_no_slot_is_left ... FAILED' "$tmp/result"
echo '定員判定を <= に変えたときに境界値テストが失敗することを確認しました。'
