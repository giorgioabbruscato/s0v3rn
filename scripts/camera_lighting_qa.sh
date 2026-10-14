#!/usr/bin/env bash
# FEAT-066: camera lighting QA (CI proxy + device-lab methodology).
# Local only — never cloud. Artifacts contain no PII (no faces, names, serials).
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

export PATH="${HOME}/flutter/bin:/Users/giorgio/flutter/bin:${PATH}"

DEVICE_NOTE="no-device"
if command -v adb >/dev/null 2>&1 && adb get-state 2>/dev/null | grep -q device; then
  DEVICE_NOTE="adb-device-present"
  echo "note: adb device present — run live lighting matrix per stages/03_verify/output/camera-lighting-qa.md"
else
  echo "note: no adb device — soft gap; CI proxy + methodology authoritative for engineering Done"
fi

if ! command -v flutter >/dev/null 2>&1; then
  echo "error: flutter not on PATH (expected ~/flutter/bin)" >&2
  exit 1
fi

echo "==> flutter test lighting_qa + verification (mobile/)"
(
  cd "$ROOT/mobile"
  flutter test test/lighting_qa_test.dart test/verification_test.dart
)

REPORT="${ROOT}/stages/03_verify/output/camera-lighting-qa.md"
test -f "$REPORT"
echo "OK: FEAT-066 camera lighting QA → ${REPORT} (${DEVICE_NOTE})"
