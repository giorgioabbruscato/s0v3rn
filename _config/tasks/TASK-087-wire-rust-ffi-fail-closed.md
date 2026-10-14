# TASK-087: Wire Rust FFI crypto; fail closed in release

**ID:** TASK-087  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** Done  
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

- [x] Release/profile builds link `sovereign-crypto` (MethodChannel) for identity seal/unseal and message seal/open — **Android** via packaged `libsovereign_mobile_ffi.so` + JNI plugin
- [x] `FixtureIdentityFfi` / fixture message bridge unreachable in release (assert/fail if native missing)
- [x] Fixtures remain only behind `kDebugMode` / test injection (`IdentityFfiBridge.forApp` / `MessageCryptoBridge.forApp`)
- [ ] Device lab: seal → Keystore persist → kill → wrong PIN fails AEAD; correct PIN restores `public_id` — residual (needs device)
- [x] Release without native lib refuses send (`ConversationErrorCode.nativeMissing` / `NATIVE_MISSING`); with Android lib, ciphertext not recoverable as plaintext prefix (`cargo test -p sovereign-mobile-ffi`)
- [x] FEAT/TASK-087 docs updated; CHANGELOG cites FEAT-087

## Implementation Notes

1. Crate `sovereign-mobile-ffi` exposes C ABI (`sov_identity_*`, `sov_message_*`) plus Android JNI entry points; Kotlin/Swift MethodChannels match Dart contracts (`generate_and_seal` / `unseal` / `seal` / `open`).
2. Rebuild Android with `./scripts/build_mobile_ffi.sh --android` (NDK + cargo-ndk). iOS needs full Xcode — soft-gap returns `NATIVE_MISSING` until CI links the staticlib.
3. Message path uses process-local HKDF+AES-GCM until Double Ratchet/X3DH session establish (soft gap; not fixture plaintext).

## Soft gaps (documented)

| Gap | Path |
|-----|------|
| iOS full Xcode staticlib link | Host has CLT only; `scripts/build_mobile_ffi.sh --ios` soft-exits; CI `.github/workflows/mobile-ffi.yml` (macos-14) builds `libsovereign_mobile_ffi.a`; iOS plugin registers channels and returns `NATIVE_MISSING` until staticlib is linked + C ABI wired |
| Device lab round-trip | Manual / FEAT-044 device job after APK with jniLibs |

## Delivered

- Crate `crates/sovereign-mobile-ffi` (cdylib/staticlib C ABI + Android JNI)
- `SovereignCryptoPlugin` (Kotlin) + `MainActivity` registration; jniLibs under `mobile/android/app/src/main/jniLibs/`
- iOS `SovereignCryptoPlugin.swift` fail-closed stub + AppDelegate registration
- `scripts/build_mobile_ffi.sh`, workflow `mobile-ffi.yml`
- Dart: `NATIVE_MISSING` PlatformException → `nativeMissing` on message bridge

## Scope

**In**

- `main.dart` identity FFI wiring; `message_crypto_bridge.dart` fail-closed path
- Native plugin / cdylib packaging for Android + iOS release (iOS CI path)

**Out**

- Changing AEAD algorithms; desktop/web FFI; Double Ratchet session establish (process-local HKDF keys until X3DH)

## Dependencies

- Soft gap docs in FEAT-051 / `_config/ffi-flutter-identity.md` (Android closed; iOS CI residual)
- Blocks credible E2EE claims for other mobile hardening TASKs (Android path ready)

## Files and Crates

- `crates/sovereign-mobile-ffi/`
- `mobile/android/.../SovereignCryptoPlugin.kt`, `jniLibs/`
- `mobile/ios/Runner/SovereignCryptoPlugin.swift`
- `mobile/lib/identity/identity_ffi_bridge.dart`, `mobile/lib/chat/message_crypto_bridge.dart`
- `scripts/build_mobile_ffi.sh`, `.github/workflows/mobile-ffi.yml`

## Test Plan

- [x] `cargo test -p sovereign-mobile-ffi` (identity round-trip / wrong PIN; message not plaintext)
- [x] Unit: release-mode bridge throws when plugin absent
- [ ] Device lab: wrong-PIN AEAD fail; round-trip identity
- [x] Android jniLibs produced by `scripts/build_mobile_ffi.sh --android`

## Documentation Updates

- FEAT-087 / this TASK; ffi-flutter-identity / message soft-gap update; CHANGELOG

## Definition of Done

- [x] Code (Android packaged; iOS soft-gap + CI path)
- [x] Tests (crate + existing Dart fail-closed)
- [x] Feature/task docs complete
- [x] Public APIs have `///` / crate docs
- [x] `CHANGELOG.md` Unreleased lists FEAT-087 / TASK-087
- [ ] Device lab evidence (residual)
