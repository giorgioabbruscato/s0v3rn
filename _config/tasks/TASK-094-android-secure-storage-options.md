# TASK-094: Explicit Android secure storage hardening

**ID:** TASK-094  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** In progress  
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

- [ ] Explicit encrypted / Keystore-backed Android options set in code
- [ ] Migration note for existing beta installs if storage backend changes
- [ ] On API 23–36 emulators, sealed value not readable as plaintext XML in app `shared_prefs`
- [ ] CHANGELOG / FEAT-087 when Done

## Scope

**In:** `secure_sealed_store.dart` Android options + migration docs  
**Out:** Changing seal blob format; iOS accessibility changes

## Dependencies

- None hard; pairs with TASK-087 for production blobs

## Files and Crates

- `mobile/lib/identity/secure_sealed_store.dart`
- `flutter_secure_storage` docs for pinned version in `pubspec.yaml`

## Implementation Notes

Follow current plugin API for the locked dependency version; document any required re-seal on upgrade.

## Test Plan

- Integration/emulator: prefs inspection negative test
- Existing identity round-trip tests still pass

## Documentation Updates

- FEAT-087; ffi/identity storage notes; CHANGELOG

## Definition of Done

- [ ] Code
- [ ] Tests / emulator evidence
- [ ] Feature/task docs complete
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] Architecture/documentation scripts pass
