#!/usr/bin/env bash
# Build sovereign-mobile-ffi for mobile packaging (TASK-087).
#
# Android (this host / CI with NDK): cargo-ndk → jniLibs
# iOS: requires full Xcode (not Command Line Tools only). Soft-gap documented
#      in _config/ffi-flutter-identity.md — GitHub Actions macos-14 + Xcode.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

ANDROID_OUT="$ROOT/mobile/android/app/src/main/jniLibs"
NDK_CANDIDATES=(
  "${ANDROID_NDK_HOME:-}"
  "${ANDROID_NDK_ROOT:-}"
  /opt/homebrew/share/android-commandlinetools/ndk/28.2.13676358
)

resolve_ndk() {
  for d in "${NDK_CANDIDATES[@]}"; do
    [[ -z "$d" ]] && continue
    if [[ -d "$d" && -f "$d/source.properties" ]]; then
      echo "$d"
      return 0
    fi
  done
  # glob under default Android SDK
  local cand
  for cand in "$HOME"/Library/Android/sdk/ndk/*; do
    if [[ -d "$cand" && -f "$cand/source.properties" ]]; then
      echo "$cand"
      return 0
    fi
  done
  return 1
}

ios_sdk_available() {
  command -v xcodebuild >/dev/null 2>&1 \
    && xcodebuild -version >/dev/null 2>&1 \
    && xcrun --sdk iphoneos --show-sdk-path >/dev/null 2>&1
}

build_android() {
  local ndk
  if ! ndk="$(resolve_ndk)"; then
    echo "ERROR: Android NDK not found. Set ANDROID_NDK_HOME or install NDK 28+." >&2
    exit 1
  fi
  export ANDROID_NDK_HOME="$ndk"
  echo "Using NDK: $ANDROID_NDK_HOME"

  if ! command -v cargo-ndk >/dev/null 2>&1; then
    echo "Installing cargo-ndk..."
    cargo install cargo-ndk --locked
  fi

  rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android

  cargo ndk \
    -t arm64-v8a -t armeabi-v7a -t x86_64 \
    -o "$ANDROID_OUT" \
    build -p sovereign-mobile-ffi --release

  echo "Android jniLibs written under $ANDROID_OUT"
  find "$ANDROID_OUT" -name 'libsovereign_mobile_ffi.so' -print
}

build_ios() {
  if ! ios_sdk_available; then
    cat <<'EOF'
SOFT GAP (TASK-087): full Xcode + iPhoneOS SDK required to link iOS staticlib.
This host has Command Line Tools only (or no iphoneos SDK).

CI path:
  1. Job: .github/workflows/mobile-ffi.yml (macos-14)
  2. rustup target add aarch64-apple-ios aarch64-apple-ios-sim
  3. ./scripts/build_mobile_ffi.sh --ios
  4. Link mobile/ios/Frameworks/libsovereign_mobile_ffi.a in Xcode / Podfile
  5. Replace SovereignCryptoPlugin.swift stub with C ABI calls (see header comments)

Until then, iOS MethodChannels return NATIVE_MISSING (fail-closed).
EOF
    return 0
  fi

  rustup target add aarch64-apple-ios aarch64-apple-ios-sim
  local out="$ROOT/mobile/ios/Frameworks"
  mkdir -p "$out"

  cargo build -p sovereign-mobile-ffi --release --target aarch64-apple-ios
  cargo build -p sovereign-mobile-ffi --release --target aarch64-apple-ios-sim

  local device="$ROOT/target/aarch64-apple-ios/release/libsovereign_mobile_ffi.a"
  local sim="$ROOT/target/aarch64-apple-ios-sim/release/libsovereign_mobile_ffi.a"
  if command -v lipo >/dev/null 2>&1; then
    lipo -create -output "$out/libsovereign_mobile_ffi.a" "$device" "$sim" 2>/dev/null \
      || cp "$device" "$out/libsovereign_mobile_ffi.a"
  else
    cp "$device" "$out/libsovereign_mobile_ffi.a"
  fi
  echo "iOS staticlib: $out/libsovereign_mobile_ffi.a"
}

usage() {
  echo "Usage: $0 [--android|--ios|--all]"
}

case "${1:---android}" in
  --android) build_android ;;
  --ios) build_ios ;;
  --all) build_android; build_ios ;;
  -h|--help) usage ;;
  *) usage; exit 1 ;;
esac
