# Verify notes — TASK-097 sealed conversation persistence

**Date:** 2026-10-15

## Automated

```bash
./scripts/check_sealed_conversation_persistence.sh
cd mobile && flutter test test/sealed_conversation_store_test.dart
```

## Soft gap — native SQLCipher

Flutter does not yet link `sqflite_sqlcipher` / FFI `local.db`. Durable path uses
Keystore/Keychain-sealed ciphertext-only blobs (`sov.chat.v1`, `sov.safety.v1`).
When SQLCipher lands, keep file under Android `databases/local.db` (TASK-091 exclusions).

## Device lab (human)

1. Send a message with distinctive plaintext.
2. Force-stop the app.
3. Confirm no sandbox file contains that plaintext string (ciphertext blob / Keystore only).
4. Lock via app bar → unlock → previews require re-decrypt.
5. Logout wipe clears sealed keys (when logout UX exposed; today `SessionDataWiper.onLogout`).
