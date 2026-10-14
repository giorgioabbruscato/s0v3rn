#!/usr/bin/env bash
# TASK-101 — Android release build with Dart obfuscation + split debug info.
# R8 minify is enabled in mobile/android/app/build.gradle.kts for release.
#
# Usage (from repo root):
#   ./scripts/build_android_release.sh                  # apk
#   ./scripts/build_android_release.sh appbundle
#   ./scripts/build_android_release.sh apk -- -PallowDebugReleaseSigning=true
#
# Symbols (keep private — never commit):
#   mobile/build/debug-info/                 (Dart)
#   mobile/build/app/outputs/mapping/release/ (R8 mapping.txt)
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
MOBILE="$ROOT/mobile"
TARGET="${1:-apk}"
shift || true

# Remaining args after optional "--" go to flutter (e.g. -PallowDebugReleaseSigning=true).
FLUTTER_EXTRA=()
if [[ "${1:-}" == "--" ]]; then
  shift
  FLUTTER_EXTRA=("$@")
elif [[ $# -gt 0 ]]; then
  FLUTTER_EXTRA=("$@")
fi

DEBUG_INFO="${SOVEREIGN_DEBUG_INFO_DIR:-$MOBILE/build/debug-info}"
mkdir -p "$DEBUG_INFO"

cd "$MOBILE"
case "$TARGET" in
  apk|appbundle)
    echo "==> flutter build $TARGET --release --obfuscate --split-debug-info=$DEBUG_INFO"
    flutter build "$TARGET" --release \
      --obfuscate \
      --split-debug-info="$DEBUG_INFO" \
      "${FLUTTER_EXTRA[@]}"
    ;;
  *)
    echo "usage: $0 [apk|appbundle] [-- flutter-args...]" >&2
    exit 2
    ;;
esac

echo "OK: release $TARGET built with Dart obfuscation (TASK-101)"
echo "Dart symbols: $DEBUG_INFO"
echo "R8 mapping:   $MOBILE/build/app/outputs/mapping/release/mapping.txt"
echo "NOTE: archive mapping + debug-info privately for crash symbolication; do not commit."
