# Verify notes — FEAT-051 / TASK-051 (Mobile beta M5)

**Date:** 2026-10-14  
**Status:** Done  
**Base commit (pre-land):** `5d76b23`

## Prerequisites

| FEAT | Status |
|------|--------|
| 044 device builds | Done (host APK; iOS CI soft gap) |
| 045 verification QA | Done (residuals #3 / #4) |

## Implementation

- `mobile/lib/identity/` — `SecureSealedStore` (Keychain/Keystore), `MemorySealedStore`, `IdentityFfiBridge` / `FixtureIdentityFfi`, Identity UI
- `mobile/lib/chat/` — local-node ciphertext smoke client + screen
- `mobile/lib/home_shell.dart` — Identity · Verify · Chat tabs
- `scripts/mobile_chat_smoke.sh` — automated send+receive against loopback `sovereign-node`
- Soft SDK: Fixture FFI (no compiled Rust AEAD in APK); host iOS needs full Xcode → CI path

## Tests

```text
cd mobile && flutter test     → 19 passed
./scripts/mobile_chat_smoke.sh → OK (send+receive ciphertext)
./scripts/mobile_device_builds.sh android → APK built (~64M)
```

| Platform | Result |
|----------|--------|
| Android APK (host) | PASS — `mobile/build/app/outputs/flutter-apk/app-release.apk` SHA-1 `1d0742af0d7204d0e766c9842e753e123df8e721` |
| iOS `--no-codesign` | Soft gap on host (Xcode.app incomplete); reproducible CI job `ios-no-codesign` (FEAT-044) |

## Gates

- `python3 scripts/validate_architecture.py` — PASS
- `python3 scripts/check_documentation.py` — PASS

## Waivers / soft gaps

1. Host iOS build impossible without full Xcode — CI path documented (same as 044).
2. Native Rust seal/unseal cdylib not linked — `FixtureIdentityFfi` for M5 store/UI; production FFI before unlock claims.
3. Full Double Ratchet mobile session UX deferred — chat smoke is ciphertext REST only.
4. Desktop/web Out of M5.

## Security

No store upload; no cloud deploy; no secrets/PII in notes. Sealed blobs only in Keystore/Keychain.
