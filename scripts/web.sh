#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
wasm-pack build crates/shf-wasm --target web --out-dir ../../web/wasm --mode no-install --release -- --locked
python3 scripts/precache.py
python3 scripts/iphone.py
