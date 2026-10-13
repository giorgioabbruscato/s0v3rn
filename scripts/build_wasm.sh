#!/usr/bin/env bash
# FEAT-058: build sovereign-wasm for the emergency web client (local only).
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
rustup target add wasm32-unknown-unknown >/dev/null
cargo build -p sovereign-wasm --target wasm32-unknown-unknown --release
mkdir -p web/public/wasm web/src/wasm-pkg
wasm-bindgen --target web --out-dir web/src/wasm-pkg \
  target/wasm32-unknown-unknown/release/sovereign_wasm.wasm
cp -f web/src/wasm-pkg/* web/public/wasm/
echo "OK: wasm → web/src/wasm-pkg + web/public/wasm"
