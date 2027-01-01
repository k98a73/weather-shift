#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
python3 -B -m unittest discover -s scripts -v
python3 -I scripts/checks.py
for manifest in Cargo.toml verification/anneal/Cargo.toml; do
    cargo fmt --manifest-path "$manifest" --all --check
    cargo clippy --manifest-path "$manifest" --all-targets -- -D warnings
    cargo test --manifest-path "$manifest" --all-targets
done
bash scripts/mutation.sh
if [ -n "$(find src -name '*.rs' ! -path src/main.rs)" ]; then
    cargo llvm-cov --all-targets --fail-under-lines 80 --ignore-filename-regex '(^|/)src/main\.rs$'
else
    echo '計測対象がないためカバレッジは未計測です。'
fi
cargo deny check
