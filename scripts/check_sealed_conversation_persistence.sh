#!/usr/bin/env bash
# TASK-097 — assert sealed conversation / safety persistence (no plaintext at rest).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
fail() { echo "ERROR: $*" >&2; exit 1; }

STORE="$ROOT/mobile/lib/chat/sealed_conversation_store.dart"
BACKEND="$ROOT/mobile/lib/chat/sealed_blob_backend.dart"
SAFETY="$ROOT/mobile/lib/safety/mute_block_store.dart"
WIPER="$ROOT/mobile/lib/security/session_data_wiper.dart"
ABS="$ROOT/mobile/lib/chat/conversation_store.dart"

[[ -f "$STORE" ]] || fail "missing sealed_conversation_store.dart"
[[ -f "$BACKEND" ]] || fail "missing sealed_blob_backend.dart"
[[ -f "$WIPER" ]] || fail "missing session_data_wiper.dart"

grep -q 'clearSessionSecrets' "$ABS" || fail "ConversationStore must define clearSessionSecrets"
grep -q 'Future<void> wipe' "$ABS" || fail "ConversationStore must define wipe"
grep -q 'ciphertext_b64' "$STORE" || fail "durable encode must use ciphertext_b64"
grep -q 'lastPreview intentionally omitted' "$STORE" \
  || fail "must document lastPreview omission"
grep -q 'plaintext intentionally omitted' "$STORE" \
  || fail "must document plaintext omission"
grep -q 'SealedMuteBlockStore' "$SAFETY" || fail "SealedMuteBlockStore required"
grep -q 'onLock' "$WIPER" || fail "SessionDataWiper.onLock required"
grep -q 'onLogout' "$WIPER" || fail "SessionDataWiper.onLogout required"
grep -q 'local.db' "$BACKEND" || fail "must document FEAT-047 local.db policy"
grep -q 'requireSqlcipher' "$BACKEND" || fail "must require SQLCipher policy flag"

# Durable encode maps must not assign a plaintext field.
if rg -n "'plaintext'\s*:" "$STORE" >/dev/null 2>&1; then
  fail "sealed conversation encode must not include plaintext JSON keys"
fi

grep -q 'SealedConversationStore\|useSealedPersistence' \
  "$ROOT/mobile/lib/home_shell.dart" \
  || fail "HomeShell must wire sealed persistence"

echo "OK: TASK-097 sealed conversation / safety persistence present"
echo "NOTE: native SQLCipher Flutter binding (sqflite_sqlcipher / FFI) remains soft gap;"
echo "      Keystore-sealed blobs satisfy no-plaintext-at-rest until local.db lands."
