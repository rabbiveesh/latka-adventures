#!/usr/bin/env bash
# Build the game into dist/: one page (web/), every level's band in one wasm (crates/latka ->
# band.js + band_bg.wasm), the levels (levels/<id>.js).
# Needs the pinned toolchain (rust-toolchain.toml) and wasm-bindgen-cli 0.2.129.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-unknown-unknown
rm -rf dist
cp -r web dist
wasm-bindgen --target no-modules --no-typescript --out-dir dist --out-name band target/wasm32-unknown-unknown/release/latka.wasm
mkdir dist/levels
cp levels/*.js dist/levels/
echo latka.veesh.me > dist/CNAME
