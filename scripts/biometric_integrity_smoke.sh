#!/usr/bin/env bash
# FEAT-060: biometric + integrity unlock smoke (CI / host — no device lab required).
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT/mobile"
flutter test test/unlock_security_test.dart test/home_shell_test.dart
echo "OK: FEAT-060 biometric/integrity smoke (fixture gates)"
