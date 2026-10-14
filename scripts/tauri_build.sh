#!/usr/bin/env bash
# FEAT-069: reproducible Tauri WebView / tauri build path.
# Headless CI without WebKit continues to use ./scripts/desktop_smoke.sh.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

echo "==> headless desktop tests (no WebKit required)"
cargo test -p sovereign-desktop --quiet
cargo test -p sovereign-desktop-tauri --lib --quiet

echo "==> Tauri CLI + build (requires platform WebView / macOS WebKit)"
cd "$ROOT/desktop"
if [[ ! -d node_modules ]]; then
  npm install
fi
npx tauri --version

# Prefer debug build for smoke hosts; set TAURI_BUNDLE=1 for release artifacts.
if [[ "${TAURI_BUNDLE:-0}" == "1" ]]; then
  npx tauri build
  echo "OK: tauri build (release). Artifacts under desktop/src-tauri/target/release/bundle/ (when bundling enabled)."
else
  # `tauri build --debug` still links WebView; proves GUI path without store upload.
  npx tauri build --debug
  echo "OK: tauri build --debug (FEAT-069). Binary under desktop/src-tauri/target/debug/."
fi

echo "OK: FEAT-069 Tauri WebView path recorded. Headless fallback: ./scripts/desktop_smoke.sh"
