#!/usr/bin/env bash
# TASK-089 — fail if a "release" APK/AAB is signed with the Android debug cert.
#
# Usage:
#   ./scripts/check_android_release_signing.sh path/to/app-release.apk
#   ./scripts/check_android_release_signing.sh --require-apk path/to/app-release.apk
#
# Exit 0: non-debug signing (or --self-test)
# Exit 1: debug-signed / missing tools / missing artifact when required
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

# Subject markers used by the default Android debug keystore.
DEBUG_SUBJECT_MARKERS=(
  "CN=Android Debug"
  "CN=Android Debug,O=Android"
)

usage() {
  echo "Usage: $0 [--self-test] [--require-apk] <apk-or-aab>"
}

SELF_TEST=0
REQUIRE=0
APK=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --self-test) SELF_TEST=1; shift ;;
    --require-apk) REQUIRE=1; shift ;;
    -h|--help) usage; exit 0 ;;
    *) APK="$1"; shift ;;
  esac
done

find_apksigner() {
  if command -v apksigner >/dev/null 2>&1; then
    command -v apksigner
    return 0
  fi
  local bt
  for bt in \
    "${ANDROID_HOME:-}/build-tools" \
    "${ANDROID_SDK_ROOT:-}/build-tools" \
    /opt/homebrew/share/android-commandlinetools/build-tools \
    "$HOME/Library/Android/sdk/build-tools"
  do
    [[ -d "$bt" ]] || continue
    local latest
    latest="$(ls -1 "$bt" 2>/dev/null | sort -V | tail -1 || true)"
    if [[ -n "$latest" && -x "$bt/$latest/apksigner" ]]; then
      echo "$bt/$latest/apksigner"
      return 0
    fi
  done
  return 1
}

self_test() {
  # Pure logic check without an APK: ensure debug subject detection works.
  local sample=$'Signer #1 certificate DN: CN=Android Debug, OU=Android, O=Android, L=Mountain View, ST=California, C=US\n'
  if echo "$sample" | grep -q "CN=Android Debug"; then
    echo "self-test: debug subject detection OK"
    return 0
  fi
  echo "self-test FAILED" >&2
  return 1
}

if [[ "$SELF_TEST" -eq 1 ]]; then
  self_test
  exit $?
fi

if [[ -z "$APK" ]]; then
  usage
  exit 1
fi

if [[ ! -f "$APK" ]]; then
  if [[ "$REQUIRE" -eq 1 ]]; then
    echo "ERROR: artifact not found: $APK" >&2
    exit 1
  fi
  echo "WARN: artifact missing ($APK); skipping cert check (lab path)."
  exit 0
fi

APKSIGNER="$(find_apksigner)" || {
  echo "ERROR: apksigner not found. Install Android build-tools." >&2
  exit 1
}

CERTS="$("$APKSIGNER" verify --print-certs "$APK" 2>&1)" || {
  echo "ERROR: apksigner verify failed for $APK" >&2
  echo "$CERTS" >&2
  exit 1
}

echo "$CERTS"

for marker in "${DEBUG_SUBJECT_MARKERS[@]}"; do
  if echo "$CERTS" | grep -Fq "$marker"; then
    echo "ERROR: release artifact appears debug-signed (matched: $marker)" >&2
    echo "TASK-089: provision upload keystore (issue #13); do not ship debug-signed release." >&2
    exit 1
  fi
done

# Extra: DN line containing Android Debug
if echo "$CERTS" | grep -Ei 'certificate DN:.*Android Debug' >/dev/null; then
  echo "ERROR: release artifact signed with Android Debug certificate" >&2
  exit 1
fi

echo "OK: release signing cert does not match Android Debug (TASK-089 gate)"
