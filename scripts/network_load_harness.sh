#!/usr/bin/env bash
# FEAT-053: local multi-peer 3-hop load harness + baseline report (no cloud).
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export SOVEREIGN_LOAD_ROUNDS="${SOVEREIGN_LOAD_ROUNDS:-200}"
export SOVEREIGN_LOAD_PAYLOAD_LEN="${SOVEREIGN_LOAD_PAYLOAD_LEN:-64}"

echo "==> cargo test -p sovereign-network load_harness"
cargo test -p sovereign-network load_harness -- --nocapture

echo "==> cargo test -p sovereign-network --test load_baseline"
cargo test -p sovereign-network --test load_baseline -- --nocapture

REPORT="${ROOT}/stages/03_verify/output/network-load-baseline.md"
test -f "$REPORT"
echo "OK: FEAT-053 baseline written → ${REPORT}"
