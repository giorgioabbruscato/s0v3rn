#!/usr/bin/env bash
# TASK-093 — assert Network Security Config denies cleartext in main/release.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
MAIN_NSC="$ROOT/mobile/android/app/src/main/res/xml/network_security_config.xml"
DBG_NSC="$ROOT/mobile/android/app/src/debug/res/xml/network_security_config.xml"
MANIFEST="$ROOT/mobile/android/app/src/main/AndroidManifest.xml"

fail() { echo "ERROR: $*" >&2; exit 1; }

[[ -f "$MAIN_NSC" ]] || fail "missing main network_security_config.xml"
[[ -f "$DBG_NSC" ]] || fail "missing debug network_security_config.xml"
[[ -f "$MANIFEST" ]] || fail "missing AndroidManifest.xml"

grep -q 'android:networkSecurityConfig="@xml/network_security_config"' "$MANIFEST" \
  || fail "manifest must reference networkSecurityConfig"

grep -q 'cleartextTrafficPermitted="false"' "$MAIN_NSC" \
  || fail "main NSC must set cleartextTrafficPermitted=false"

# Main must not permit cleartext globally.
if grep -q 'cleartextTrafficPermitted="true"' "$MAIN_NSC"; then
  fail "main NSC must not permit cleartext"
fi

grep -q 'cleartextTrafficPermitted="false"' "$DBG_NSC" \
  || fail "debug NSC base must deny cleartext"
grep -q 'localhost' "$DBG_NSC" || fail "debug NSC must allowlist localhost"
grep -q '127.0.0.1' "$DBG_NSC" || fail "debug NSC must allowlist 127.0.0.1"

echo "OK: TASK-093 NSC cleartext deny (debug localhost allowlist only)"
