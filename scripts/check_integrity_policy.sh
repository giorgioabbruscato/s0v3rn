#!/usr/bin/env bash
# TASK-099 — assert integrity policy + host detector wiring.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
fail() { echo "ERROR: $*" >&2; exit 1; }

DART="$ROOT/mobile/lib/security/device_integrity.dart"
ACK="$ROOT/mobile/lib/security/integrity_unknown_screen.dart"
AND="$ROOT/mobile/android/app/src/main/kotlin/chat/sovereign/sovereignchat/IntegrityPlugin.kt"
IOS="$ROOT/mobile/ios/Runner/IntegrityPlugin.swift"
POLICY="$ROOT/_config/security/integrity-policy.md"

[[ -f "$DART" ]] || fail "missing device_integrity.dart"
[[ -f "$ACK" ]] || fail "missing integrity_unknown_screen.dart"
[[ -f "$AND" ]] || fail "missing IntegrityPlugin.kt"
[[ -f "$IOS" ]] || fail "missing IntegrityPlugin.swift"
[[ -f "$POLICY" ]] || fail "missing integrity-policy.md"

grep -q 'IntegrityPolicyKind' "$DART" || fail "must define IntegrityPolicyKind"
grep -q 'requireAckOnUnknown' "$DART" || fail "standard policy must require ack"
grep -q 'blockOnUnknown' "$DART" || fail "highRisk must block on unknown"
grep -q 'sovereign.integrity' "$DART" || fail "must use sovereign.integrity channel"
grep -q 'integrity-unknown-ack' "$ACK" || fail "ack screen must expose ack control"
grep -q 'Root indicators\|su' "$AND" || fail "Android plugin must probe root signals"
grep -q 'Cydia\|Jailbreak\|jb_path' "$IOS" || fail "iOS plugin must probe jailbreak signals"
grep -q 'IntegrityPlugin' \
  "$ROOT/mobile/android/app/src/main/kotlin/chat/sovereign/sovereignchat/MainActivity.kt" \
  || fail "MainActivity must register IntegrityPlugin"
grep -q 'IntegrityPlugin' "$ROOT/mobile/ios/Runner/AppDelegate.swift" \
  || fail "AppDelegate must register IntegrityPlugin"
grep -q 'IntegrityUnknownScreen' "$ROOT/mobile/lib/security/unlock_screen.dart" \
  || fail "UnlockScreen must surface IntegrityUnknownScreen"

echo "OK: TASK-099 integrity checker policy + host detector present"
echo "NOTE: device-lab rooted emulator verify remains human (soft gap);"
echo "      heuristics are residual — PIN/AEAD remain primary."
