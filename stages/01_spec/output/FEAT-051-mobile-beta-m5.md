# FEAT-051: Mobile beta milestone (M5)

**ID:** FEAT-051  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Roadmap milestone **M5 (Mobile Beta)** requires iOS and Android builds that real testers can install and exercise for identity, verification, and basic E2EE chat. Soft-gap work on device builds and manual verification QA (FEAT-044–045) must land before this gate; without a milestone FEAT, those prereqs and Keystore/Keychain wiring can ship without a clear “beta ready” definition.

## Behavior

Happy path: after FEAT-044 and FEAT-045 are Done (or explicitly waived with linked issues), the Flutter `mobile/` app installs on Android and iOS (device or device farm), uses a Keychain/Keystore-backed `IdentityKeyStore` path for sealed identity persistence, exposes the existing verification UI against real FFI/bridge data where available, and completes a core 1:1 chat smoke (send/receive encrypted message against a local or documented test node).

Edge cases and failure behavior:

- Device build or store-signing failure → M5 blocked; record in verify-notes; do not claim M5 Done.
- Manual verification QA incomplete → Done only if remaining checklist items are waived with issue links citing residual risk.
- Keystore/Keychain unavailable on emulator → typed `BACKEND` / storage error; documented simulator fallback for CI only; production path remains OS-backed.
- Chat smoke fails (node down, session missing) → fail M5 acceptance; file issues; no PII in logs or artifacts.
- Desktop (Tauri) / emergency web client → out of this milestone’s success criteria (deferred Phase 5 backlog).

## Architecture

Tracking + gate feature over Phase 5 client stack:

- Flutter UI: `mobile/` (verification UI from FEAT-011; chat smoke screens/flows as needed)
- Crypto: `crates/sovereign-crypto` via FFI only (no Dart cryptography)
- Persistence: `IdentityKeyStore` trait (`crates/sovereign-storage`); **mobile backends** implement the same trait via FFI/plugins (iOS Keychain, Android Keystore) per ADR-001 and `_config/ffi-flutter-identity.md`
- Network smoke: existing `sovereign-api` / local `sovereign-node` as documented for testers

Data flow: unlock (PIN/biometric gate) → Rust seal/unseal → mobile `IdentityKeyStore` save/load → verification + session/chat APIs → encrypted blobs only on the wire.

Dependencies: FEAT/TASK-044 (device builds), FEAT/TASK-045 (manual verification QA); ADR-001; FEAT-003/007 (seal + FFI contract); FEAT-011 (verification UI).

## Public APIs / UI Surfaces

- Installable Android APK / iOS build (from FEAT-044 path)
- Identity unlock / restore using mobile Keystore/Keychain-backed store (TASK-051 wiring)
- Verification screen (emoji/checksum/QR) usable on device
- Minimal chat smoke UI or documented FFI-driven scripted smoke against a test node

Errors callers observe: FFI codes from `_config/ffi-flutter-identity.md` (`AEAD_FAILED`, `NOT_FOUND`, `BACKEND`, etc.) with safe messages only.

## Security and Privacy

- Identity private material never in Dart plaintext at rest; sealed blobs only in Keystore/Keychain
- No PII in QA artifacts, screenshots, or device logs
- No Dart crypto libraries (architecture gate)
- Soft gaps remaining after M5 must be listed; do not claim external audit (that is FEAT-046 → M6)

## Configuration, Limits, and TTLs

- Build flavors / env for test node URL as documented in mobile README or sprint verify-notes
- Simulator Keystore limitations documented; real-device path preferred for acceptance
- None additional beyond existing identity KDF / session TTLs

## Testing

- Device/farm install from FEAT-044 artifacts
- Manual sections from FEAT-045 closed or waived with issues
- Automated: `flutter test` green; FFI/store round-trip tests for mobile store backend (unit or integration as available)
- Chat smoke: documented steps + pass/fail recorded in `stages/03_verify/output/` or sprint notes
- Coverage: mobile harness thresholds when `lcov` available; Rust FFI helpers meet crate thresholds

## Related Documents

- ADRs: ADR-001 (`_config/adr/ADR-001-identity-seal-and-keystore.md`); `_config/architecture-decisions.md` (Flutter + Rust FFI)
- Phase / sprint: `_config/phases/05_PHASE_5_CLIENT_SYSTEMS.md`; `_config/phases/06_IMPLEMENTATION_ROADMAP.md` (M5); `_config/sprints/13_SPRINT_7_TASKS.md` Task 7.8
- Tasks: TASK-051
- Prerequisites: FEAT/TASK-044, FEAT/TASK-045
- FFI: `_config/ffi-flutter-identity.md`
- Changelog: Unreleased item referencing FEAT-051 (on implementation)

## How to Operate / Debug

1. Confirm FEAT-044/045 status (or waiver issues).
2. Install build on Android + iOS; unlock identity; confirm store survives app restart.
3. Run verification UI against a peer; run chat smoke against documented test node.
4. On Keystore errors, check OS secure-storage entitlements / device settings; never log sealed blob hex or PIN.
5. Record evidence paths in verify-notes; roll back by uninstalling beta builds and rotating test identities.
