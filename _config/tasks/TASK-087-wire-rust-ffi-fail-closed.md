# TASK-087: Wire Rust FFI crypto; fail closed in release

**ID:** TASK-087  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** In progress  
**Priority:** Critical  
**Audit findings:** M-01, M-02  
**MASVS:** MASVS-CRYPTO-1, MASVS-CRYPTO-2, MASVS-AUTH-2  
**Owner area:** crypto / mobile  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Replace fixture identity and message crypto bridges in production entrypoints with linked `sovereign-crypto` FFI, and fail closed in release/profile when the native plugin is missing so the app never seals with marker/plaintext envelopes.

## Problem summary

`FixtureIdentityFfi` and `FixtureMessageCryptoBridge` (via `MissingPluginException` fallback) are not AEAD. Shipping them as the default path is a false E2EE posture and can embed recoverable plaintext on the wire.

## Acceptance Criteria

- [ ] Release/profile builds link `sovereign-crypto` (MethodChannel / flutter_rust_bridge) for identity seal/unseal and message seal/open
- [x] `FixtureIdentityFfi` / fixture message bridge unreachable in release (assert/fail if native missing) — Dart fail-closed landed
- [x] Fixtures remain only behind `kDebugMode` / test injection (`IdentityFfiBridge.forApp` / `MessageCryptoBridge.forApp`)
- [ ] Device: seal → Keystore persist → kill → wrong PIN fails AEAD; correct PIN restores `public_id`
- [x] Release without native lib refuses send (`ConversationErrorCode.nativeMissing` / `NATIVE_MISSING`); with lib, ciphertext not recoverable as plaintext prefix — **native cdylib still soft-gap**
- [ ] FEAT/TASK-087 docs updated when Done; CHANGELOG cites FEAT-087

## Partial progress (this tick)

- `NativeIdentityFfi` + fail-closed `NativeMessageCryptoBridge` (no silent release fixture)
- App entrypoints use `*.forApp()`; unit tests in `mobile/test/ffi_fail_closed_test.dart`
- Remaining: link/package `sovereign-crypto` cdylib for Android/iOS release MethodChannels

## Scope

**In**

- `main.dart` identity FFI wiring; `message_crypto_bridge.dart` fail-closed path
- Native plugin / cdylib packaging for Android + iOS release

**Out**

- Changing AEAD algorithms; desktop/web FFI; new chat product features

## Dependencies

- Soft gap docs in FEAT-051 / `_config/ffi-flutter-identity.md`
- Blocks credible E2EE claims for other mobile hardening TASKs

## Files and Crates

- `mobile/lib/main.dart`, `mobile/lib/identity/identity_ffi_bridge.dart`
- `mobile/lib/chat/message_crypto_bridge.dart`
- `crates/sovereign-crypto`, `_config/ffi-flutter-identity.md`

## Implementation Notes

1. Wire identity + message channels to Rust `seal` / `unseal` / `seal_message` / `open_message`.
2. Remove silent fixture fallback outside debug/tests.
3. Keep architecture gate: no Dart crypto packages.

## Test Plan

- Unit: release-mode bridge throws when plugin absent (inject)
- Device lab: wrong-PIN AEAD fail; round-trip identity
- Binary check: release exports native seal/unseal symbols

## Documentation Updates

- FEAT-087 / this TASK; ffi-flutter-identity soft-gap closure; CHANGELOG

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
