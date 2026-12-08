#!/usr/bin/env bash
# Build the game into dist/: one page (web/index.html) running the Bevy app (app/, package
# latka_game: every level, the title and the level select, every band from crates/latka) as one wasm.
# Needs the pinned toolchain (rust-toolchain.toml) and wasm-bindgen-cli 0.2.129.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build -p latka_game --target wasm32-unknown-unknown --profile wasm-release --no-default-features
rm -rf dist
mkdir dist
cp web/index.html dist/
wasm-bindgen --target web --remove-name-section --no-typescript --out-dir dist --out-name latka "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/wasm-release/latka.wasm"
echo latka.veesh.me > dist/CNAME
