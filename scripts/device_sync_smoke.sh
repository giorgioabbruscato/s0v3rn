#!/usr/bin/env bash
# FEAT-059: multi-device pairing + sync merge smoke (local only).
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
cargo test -p sovereign-crypto --lib device_sync -- --nocapture
cargo test -p sovereign-wasm pairing_registry_native -- --nocapture
echo "OK: FEAT-059 device_sync smoke"
