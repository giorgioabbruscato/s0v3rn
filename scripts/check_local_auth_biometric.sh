#!/usr/bin/env bash
# TASK-095 — assert local_auth wiring + FlutterFragmentActivity + PIN invariant docs.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
fail() { echo "ERROR: $*" >&2; exit 1; }

grep -q 'local_auth:' "$ROOT/mobile/pubspec.yaml" \
  || fail "pubspec must depend on local_auth"

MAIN="$ROOT/mobile/android/app/src/main/kotlin/chat/sovereign/sovereignchat/MainActivity.kt"
grep -q 'FlutterFragmentActivity' "$MAIN" \
  || fail "MainActivity must extend FlutterFragmentActivity for local_auth"

grep -q 'USE_BIOMETRIC' "$ROOT/mobile/android/app/src/main/AndroidManifest.xml" \
  || fail "AndroidManifest must declare USE_BIOMETRIC"

grep -q 'NSFaceIDUsageDescription' "$ROOT/mobile/ios/Runner/Info.plist" \
  || fail "Info.plist must declare NSFaceIDUsageDescription"

GATE="$ROOT/mobile/lib/security/biometric_gate.dart"
grep -q 'PluginLocalAuthDriver\|LocalAuthentication' "$GATE" \
  || fail "biometric_gate must wire local_auth"
grep -q 'PIN remains the AEAD root\|AEAD root' "$GATE" \
  || fail "biometric_gate must document PIN AEAD invariant"
grep -q 'biometricOnly: true' "$GATE" \
  || fail "authenticate must use biometricOnly (device PIN is not AEAD root)"

echo "OK: TASK-095 local_auth biometric gate wiring present"
echo "NOTE: device-lab OS prompt verify remains human (soft gap)."
