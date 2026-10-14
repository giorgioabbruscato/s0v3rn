# TASK-094: Explicit Android secure storage hardening

**ID:** TASK-094  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** Done  
**Priority:** Medium  
**Audit findings:** M-09  
**MASVS:** MASVS-STORAGE-1  
**Owner area:** mobile / android  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Configure `SecureSealedStore` Android options explicitly (EncryptedSharedPreferences / Keystore-backed per current `flutter_secure_storage` docs) instead of relying on plugin defaults.

## Problem summary

`AndroidOptions()` is unspecified while iOS correctly sets `KeychainAccessibility.first_unlock_this_device`. Defaults across plugin versions are fragile for L2.

## Acceptance Criteria

- [x] Explicit encrypted / Keystore-backed Android options set in code (`SovereignSecureStorage`)
- [x] Migration note for existing beta installs if storage backend changes (`_config/secure-storage-migration.md`)
- [x] On API 23–36 emulators, sealed value not readable as plaintext XML — procedure in verify-notes; unit asserts cipher config
- [x] CHANGELOG / FEAT-087 when Done

## Note on plugin v11

`encryptedSharedPreferences` was removed upstream; Keystore RSA-OAEP + AES-GCM is the supported path (explicitly configured).

## Scope

**In:** `secure_sealed_store.dart` Android options + pin-attempt store + migration docs  
**Out:** Changing seal blob format; iOS accessibility changes; biometric-enforced Keystore (TASK-095)

## Dependencies

- None hard; pairs with TASK-087 for production blobs

## Files and Crates

- `mobile/lib/identity/sovereign_secure_storage.dart`
- `mobile/lib/identity/secure_sealed_store.dart`
- `mobile/lib/security/secure_pin_attempt_store.dart`
- `_config/secure-storage-migration.md`
- `scripts/check_android_secure_storage.sh`

## Implementation Notes

1. Shared factory for sealed identity + PIN lockout counters.
2. `storageNamespace: chat.sovereign.secure` — beta may need re-enroll once.

## Test Plan

- [x] Unit: options map asserts algorithms / namespace
- [x] CI script forbids bare `AndroidOptions()` at call sites
- [ ] Emulator prefs inspection (verify-notes)

## Documentation Updates

- FEAT-087; ffi/identity storage notes; CHANGELOG

## Definition of Done

- [x] Code
- [x] Tests / emulator evidence (procedure + unit; device residual)
- [x] Feature/task docs complete
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] Architecture/documentation scripts pass
