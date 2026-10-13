#!/usr/bin/env bash
# FEAT-054: cover-traffic battery profile (synthetic host/CI + optional device note).
# Local only — never cloud. Artifacts contain no PII.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

DEVICE_NOTE="synthetic"
if command -v adb >/dev/null 2>&1 && adb get-state 2>/dev/null | grep -q device; then
  export SOVEREIGN_COVER_DEVICE=1
  DEVICE_NOTE="adb-device-present"
  echo "note: adb device present — synthetic report still authoritative for CI; run batterystats manually per cover-battery-profile.md"
else
  echo "note: no adb device — soft gap; synthetic harness + methodology documented"
fi

echo "==> cargo test -p sovereign-network battery_profile"
cargo test -p sovereign-network battery_profile -- --nocapture

echo "==> cargo test -p sovereign-network --test cover_battery_baseline"
cargo test -p sovereign-network --test cover_battery_baseline -- --nocapture

REPORT="${ROOT}/stages/03_verify/output/cover-battery-profile.md"
test -f "$REPORT"
echo "OK: FEAT-054 cover battery profile → ${REPORT} (${DEVICE_NOTE})"
