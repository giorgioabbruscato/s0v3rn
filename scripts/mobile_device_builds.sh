#!/usr/bin/env bash
# FEAT-044 / TASK-044 — host path for Android APK + iOS --no-codesign builds.
# Usage:
#   ./scripts/mobile_device_builds.sh          # both (skips platforms missing toolchain)
#   ./scripts/mobile_device_builds.sh android
#   ./scripts/mobile_device_builds.sh ios
#   ./scripts/mobile_device_builds.sh both --strict  # fail if either platform skipped
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MOBILE="$ROOT/mobile"
TARGET="${1:-both}"
STRICT=0
if [[ "${2:-}" == "--strict" ]] || [[ "${1:-}" == "--strict" ]]; then
  STRICT=1
fi
if [[ "${1:-}" == "--strict" ]]; then
  TARGET="both"
fi

if [[ -x "${FLUTTER_BIN:-}" ]]; then
  FLUTTER="$FLUTTER_BIN"
elif command -v flutter >/dev/null 2>&1; then
  FLUTTER="$(command -v flutter)"
elif [[ -x "$HOME/flutter/bin/flutter" ]]; then
  FLUTTER="$HOME/flutter/bin/flutter"
else
  echo "error: flutter not found. Install Flutter stable and put it on PATH," >&2
  echo "       or set FLUTTER_BIN=/path/to/flutter" >&2
  exit 1
fi

export PATH="$(dirname "$FLUTTER"):${PATH}"

# Prefer JDK 17 for the Android Gradle toolchain when JAVA_HOME is unset.
if [[ -z "${JAVA_HOME:-}" ]]; then
  if [[ -d /opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home ]]; then
    export JAVA_HOME=/opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home
  elif [[ -d /opt/homebrew/opt/openjdk/libexec/openjdk.jdk/Contents/Home ]]; then
    export JAVA_HOME=/opt/homebrew/opt/openjdk/libexec/openjdk.jdk/Contents/Home
  fi
fi
if [[ -n "${JAVA_HOME:-}" ]]; then
  export PATH="${JAVA_HOME}/bin:${PATH}"
fi

echo "==> Flutter: $($FLUTTER --version | head -n 1)"
echo "==> Commit: $(git -C "$ROOT" rev-parse HEAD)"
echo "==> Doctor (summary):"
"$FLUTTER" doctor || true

cd "$MOBILE"
"$FLUTTER" pub get

ANDROID_OK=0
IOS_OK=0
ANDROID_SKIP=0
IOS_SKIP=0

run_android() {
  if [[ -z "${ANDROID_HOME:-}${ANDROID_SDK_ROOT:-}" ]] && [[ ! -d "$HOME/Library/Android/sdk" ]] && [[ ! -d /opt/homebrew/share/android-commandlinetools ]]; then
    echo "SKIP android: Android SDK not found (set ANDROID_HOME or install cmdline-tools)."
    ANDROID_SKIP=1
    return 0
  fi
  if [[ -z "${ANDROID_HOME:-}" && -z "${ANDROID_SDK_ROOT:-}" ]]; then
    if [[ -d /opt/homebrew/share/android-commandlinetools ]]; then
      export ANDROID_HOME=/opt/homebrew/share/android-commandlinetools
      export ANDROID_SDK_ROOT="$ANDROID_HOME"
    elif [[ -d "$HOME/Library/Android/sdk" ]]; then
      export ANDROID_HOME="$HOME/Library/Android/sdk"
      export ANDROID_SDK_ROOT="$ANDROID_HOME"
    fi
  fi
  if ! command -v java >/dev/null 2>&1 || ! java -version >/dev/null 2>&1; then
    echo "SKIP android: JDK not found (install openjdk@17; set JAVA_HOME)."
    ANDROID_SKIP=1
    return 0
  fi
  # Flutter Gradle plugin expects NDK 28.2.x; install once when sdkmanager exists.
  if command -v sdkmanager >/dev/null 2>&1 && [[ -n "${ANDROID_HOME:-}" && ! -d "${ANDROID_HOME}/ndk/28.2.13676358" ]]; then
    echo "==> Installing Android NDK 28.2.13676358 (one-time)"
    yes | sdkmanager --sdk_root="$ANDROID_HOME" "ndk;28.2.13676358" >/dev/null || true
  fi
  # TASK-101: Dart obfuscation; R8 enabled in Gradle release. Lab hosts may need
  # SOVEREIGN_ANDROID_RELEASE_ARGS='-PallowDebugReleaseSigning=true'.
  DEBUG_INFO="$MOBILE/build/debug-info"
  mkdir -p "$DEBUG_INFO"
  echo "==> flutter build apk --release --obfuscate --split-debug-info=$DEBUG_INFO"
  # shellcheck disable=SC2086
  "$FLUTTER" build apk --release \
    --obfuscate \
    --split-debug-info="$DEBUG_INFO" \
    ${SOVEREIGN_ANDROID_RELEASE_ARGS:-}
  APK="$MOBILE/build/app/outputs/flutter-apk/app-release.apk"
  test -f "$APK"
  ls -lh "$APK"
  echo "ANDROID_ARTIFACT=$APK"
  ANDROID_OK=1
}

run_ios() {
  if ! xcodebuild -version >/dev/null 2>&1; then
    echo "SKIP ios: full Xcode required (xcodebuild unavailable or CLT-only)."
    IOS_SKIP=1
    return 0
  fi
  DEBUG_INFO_IOS="$MOBILE/build/debug-info"
  mkdir -p "$DEBUG_INFO_IOS"
  echo "==> flutter build ios --release --no-codesign --obfuscate"
  "$FLUTTER" build ios --release --no-codesign \
    --obfuscate \
    --split-debug-info="$DEBUG_INFO_IOS"
  APP_DIR="$MOBILE/build/ios/iphoneos/Runner.app"
  test -d "$APP_DIR"
  du -sh "$APP_DIR"
  echo "IOS_ARTIFACT=$APP_DIR"
  IOS_OK=1
}

case "$TARGET" in
  android) run_android ;;
  ios) run_ios ;;
  both)
    run_android
    run_ios
    ;;
  *)
    echo "usage: $0 [android|ios|both] [--strict]" >&2
    exit 2
    ;;
esac

echo "==> Summary android_ok=$ANDROID_OK android_skip=$ANDROID_SKIP ios_ok=$IOS_OK ios_skip=$IOS_SKIP"
if [[ "$STRICT" -eq 1 ]]; then
  if [[ "$ANDROID_OK" -ne 1 || "$IOS_OK" -ne 1 ]]; then
    echo "error: --strict requires both platforms to build successfully." >&2
    echo "CI path: .github/workflows/mobile-device-builds.yml" >&2
    exit 1
  fi
fi

if [[ "$ANDROID_OK" -eq 0 && "$IOS_OK" -eq 0 ]]; then
  echo "error: no platform build succeeded. See CI workflow or install toolchains." >&2
  exit 1
fi
