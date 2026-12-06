#!/usr/bin/env bash
# Build the whole site into dist/: every level's band (wasm), then the pages.
# Needs the pinned toolchain (rust-toolchain.toml) and wasm-bindgen-cli 0.2.129.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-unknown-unknown
for dir in levels/*/; do
  id=$(basename "$dir")
  wasm-bindgen --target no-modules --out-dir "target/pkg/$id" "target/wasm32-unknown-unknown/release/$id.wasm"
done
python3 scripts/assemble.py
