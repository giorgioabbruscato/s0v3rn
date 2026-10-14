#!/usr/bin/env bash
# TASK-094 — assert SovereignSecureStorage uses explicit Android cipher options.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SRC="$ROOT/mobile/lib/identity/sovereign_secure_storage.dart"
fail() { echo "ERROR: $*" >&2; exit 1; }

[[ -f "$SRC" ]] || fail "missing sovereign_secure_storage.dart"

grep -q 'RSA_ECB_OAEPwithSHA_256andMGF1Padding' "$SRC" \
  || fail "must set RSA OAEP key cipher explicitly"
grep -q 'AES_GCM_NoPadding' "$SRC" \
  || fail "must set AES-GCM storage cipher explicitly"
grep -q 'storageNamespace' "$SRC" \
  || fail "must set storageNamespace"
grep -q 'chat.sovereign.secure' "$SRC" \
  || fail "must use chat.sovereign.secure namespace"

# Call sites must not use bare AndroidOptions() anymore.
if rg -n 'AndroidOptions\(\)' \
  "$ROOT/mobile/lib/identity/secure_sealed_store.dart" \
  "$ROOT/mobile/lib/security/secure_pin_attempt_store.dart" >/dev/null 2>&1; then
  fail "call sites must use SovereignSecureStorage, not bare AndroidOptions()"
fi

grep -q 'SovereignSecureStorage.create' \
  "$ROOT/mobile/lib/identity/secure_sealed_store.dart" \
  || fail "SecureSealedStore must use SovereignSecureStorage.create"

echo "OK: TASK-094 explicit Android Keystore secure storage options present"
