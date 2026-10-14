#!/usr/bin/env bash
# TASK-092 — assert Android FLAG_SECURE + iOS/Flutter privacy hooks exist.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
fail() { echo "ERROR: $*" >&2; exit 1; }

MAIN="$ROOT/mobile/android/app/src/main/kotlin/chat/sovereign/sovereignchat/MainActivity.kt"
APP_DEL="$ROOT/mobile/ios/Runner/AppDelegate.swift"
SCENE="$ROOT/mobile/ios/Runner/SceneDelegate.swift"
GUARD="$ROOT/mobile/lib/security/screen_privacy_guard.dart"

[[ -f "$MAIN" ]] || fail "missing MainActivity"
grep -q 'FLAG_SECURE' "$MAIN" || fail "MainActivity must set FLAG_SECURE (TASK-092)"

[[ -f "$APP_DEL" ]] || fail "missing AppDelegate"
grep -q 'privacyCover\|PrivacyCover\|ios-privacy-cover' "$APP_DEL" \
  || fail "AppDelegate must install privacy cover on resign/background"

[[ -f "$SCENE" ]] || fail "missing SceneDelegate"
grep -q 'privacyCover\|PrivacyCover\|ios-privacy-cover' "$SCENE" \
  || fail "SceneDelegate must install privacy cover (UIScene)"

[[ -f "$GUARD" ]] || fail "missing ScreenPrivacyGuard"
grep -q 'screen-privacy-overlay' "$GUARD" \
  || fail "Flutter ScreenPrivacyGuard overlay key missing"

grep -q 'ScreenPrivacyGuard' "$ROOT/mobile/lib/main.dart" \
  || fail "main.dart must wrap home in ScreenPrivacyGuard"

echo "OK: TASK-092 screenshot / app-switcher protection hooks present"
echo "NOTE: iOS device app-switcher verify needs full Xcode (soft gap / CI macos)."
