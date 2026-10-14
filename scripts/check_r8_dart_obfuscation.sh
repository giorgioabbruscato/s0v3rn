#!/usr/bin/env bash
# TASK-101 — assert R8 minify + Dart obfuscation wiring for release.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
fail() { echo "ERROR: $*" >&2; exit 1; }

GRADLE="$ROOT/mobile/android/app/build.gradle.kts"
PROGUARD="$ROOT/mobile/android/app/proguard-rules.pro"
BUILD_SH="$ROOT/scripts/build_android_release.sh"
DEVICE_YML="$ROOT/.github/workflows/mobile-device-builds.yml"
SIGN_YML="$ROOT/.github/workflows/android-release-signing.yml"
GITIGNORE="$ROOT/.gitignore"
README="$ROOT/mobile/README.md"

[[ -f "$GRADLE" ]] || fail "missing build.gradle.kts"
[[ -f "$PROGUARD" ]] || fail "missing proguard-rules.pro"
[[ -x "$BUILD_SH" || -f "$BUILD_SH" ]] || fail "missing build_android_release.sh"

grep -q 'isMinifyEnabled = true' "$GRADLE" || fail "release must set isMinifyEnabled = true"
grep -q 'isShrinkResources = true' "$GRADLE" || fail "release must set isShrinkResources = true"
grep -q 'proguard-rules.pro' "$GRADLE" || fail "release must reference proguard-rules.pro"
grep -q 'io.flutter' "$PROGUARD" || fail "proguard must keep Flutter classes"
grep -q 'chat.sovereign.sovereignchat' "$PROGUARD" || fail "proguard must keep app plugins"
grep -q -- '--obfuscate' "$BUILD_SH" || fail "build script must pass --obfuscate"
grep -q -- '--split-debug-info' "$BUILD_SH" || fail "build script must pass --split-debug-info"
grep -q -- '--obfuscate' "$DEVICE_YML" || fail "mobile-device-builds.yml must obfuscate release APK"
grep -q -- '--split-debug-info' "$DEVICE_YML" || fail "mobile-device-builds.yml must split debug info"
grep -q -- '--obfuscate' "$SIGN_YML" || fail "android-release-signing.yml must obfuscate when building"
grep -q 'debug-info' "$GITIGNORE" || fail ".gitignore must exclude Dart debug-info symbols"
grep -q 'mapping' "$GITIGNORE" || fail ".gitignore must mention R8 mapping exclusion"
grep -q 'TASK-101\|obfuscat' "$README" || fail "mobile README must document TASK-101"

echo "OK: TASK-101 R8 + Dart obfuscation wiring present"
echo "NOTE: APK dex / symbolication dry-run needs a release build (CI or host SDK)."
