#!/usr/bin/env bash
# TASK-102 — assert release INTERNET + ATS alignment (with TASK-093 NSC).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
fail() { echo "ERROR: $*" >&2; exit 1; }

MAIN="$ROOT/mobile/android/app/src/main/AndroidManifest.xml"
PLIST="$ROOT/mobile/ios/Runner/Info.plist"
NSC="$ROOT/mobile/android/app/src/main/res/xml/network_security_config.xml"
DOCS="$ROOT/_config/security/mobile-network-transport.md"

[[ -f "$MAIN" ]] || fail "missing main AndroidManifest.xml"
[[ -f "$PLIST" ]] || fail "missing Info.plist"
[[ -f "$NSC" ]] || fail "missing main NSC"
[[ -f "$DOCS" ]] || fail "missing mobile-network-transport.md"

grep -q 'android.permission.INTERNET' "$MAIN" \
  || fail "main manifest must declare INTERNET (TASK-102)"
grep -q 'TASK-102' "$MAIN" || fail "main INTERNET must cite TASK-102"
grep -q 'TASK-093' "$MAIN" || fail "main INTERNET comment must cite TASK-093 pairing"

grep -q 'cleartextTrafficPermitted="false"' "$NSC" \
  || fail "main NSC must deny cleartext (TASK-093 prerequisite)"
if grep -q 'cleartextTrafficPermitted="true"' "$NSC"; then
  fail "main NSC must not permit cleartext"
fi

grep -q 'NSAppTransportSecurity' "$PLIST" \
  || fail "Info.plist must declare NSAppTransportSecurity (TASK-102)"
grep -q 'NSAllowsArbitraryLoads' "$PLIST" \
  || fail "Info.plist must set NSAllowsArbitraryLoads explicitly"

# Ensure arbitrary loads are false (not true).
if grep -A2 'NSAllowsArbitraryLoads' "$PLIST" | grep -q '<true/>'; then
  fail "NSAllowsArbitraryLoads must be false"
fi
grep -A2 'NSAllowsArbitraryLoads' "$PLIST" | grep -q '<false/>' \
  || fail "NSAllowsArbitraryLoads must be <false/>"

grep -q 'INTERNET' "$DOCS" || fail "transport docs must cover INTERNET"
grep -q 'ATS\|NSAllowsArbitraryLoads' "$DOCS" || fail "transport docs must cover ATS"

# NodeConfig release HTTPS-only still present.
grep -q 'isRelease' "$ROOT/mobile/lib/settings/node_config.dart" \
  || fail "NodeConfig must gate release HTTPS-only"

echo "OK: TASK-102 release INTERNET + ATS alignment present"
echo "NOTE: device-lab HTTPS smoke remains human soft gap; cleartext remote must fail."
