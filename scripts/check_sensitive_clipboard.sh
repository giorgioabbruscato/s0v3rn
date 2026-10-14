#!/usr/bin/env bash
# TASK-096 — assert sensitive clipboard wiring (no bare Clipboard.setData on invite/devices).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
fail() { echo "ERROR: $*" >&2; exit 1; }

DART="$ROOT/mobile/lib/security/sensitive_clipboard.dart"
AND="$ROOT/mobile/android/app/src/main/kotlin/chat/sovereign/sovereignchat/SensitiveClipboardPlugin.kt"
IOS="$ROOT/mobile/ios/Runner/SensitiveClipboardPlugin.swift"
INVITE="$ROOT/mobile/lib/invite/invite_share_screen.dart"
DEVICES="$ROOT/mobile/lib/devices/devices_screen.dart"

[[ -f "$DART" ]] || fail "missing sensitive_clipboard.dart"
[[ -f "$AND" ]] || fail "missing SensitiveClipboardPlugin.kt"
[[ -f "$IOS" ]] || fail "missing SensitiveClipboardPlugin.swift"

grep -q 'sovereign.clipboard' "$DART" || fail "Dart must use sovereign.clipboard channel"
grep -q 'EXTRA_IS_SENSITIVE' "$AND" || fail "Android must set EXTRA_IS_SENSITIVE"
grep -q 'expirationDate' "$IOS" || fail "iOS must set pasteboard expirationDate"
grep -q 'SensitiveClipboard' "$INVITE" || fail "invite screen must use SensitiveClipboard"
grep -q 'SensitiveClipboard' "$DEVICES" || fail "devices screen must use SensitiveClipboard"

if rg -n 'Clipboard\.setData' "$INVITE" "$DEVICES" >/dev/null 2>&1; then
  fail "invite/devices must not call Clipboard.setData directly"
fi

# Recovery material must not appear as a clipboard kind.
if rg -n 'recoveryPhrase|mnemonic|SensitiveClipboardKind\.recovery' \
  "$DART" "$INVITE" "$DEVICES" >/dev/null 2>&1; then
  fail "recovery material must never be a SensitiveClipboard kind/path"
fi

grep -q 'SensitiveClipboardPlugin' \
  "$ROOT/mobile/android/app/src/main/kotlin/chat/sovereign/sovereignchat/MainActivity.kt" \
  || fail "MainActivity must register SensitiveClipboardPlugin"
grep -q 'SensitiveClipboardPlugin' \
  "$ROOT/mobile/ios/Runner/AppDelegate.swift" \
  || fail "AppDelegate must register SensitiveClipboardPlugin"

echo "OK: TASK-096 sensitive clipboard hardening present"
echo "NOTE: device-lab Android 13+ overlay / iOS pasteboard TTL remain human (soft gap)."
