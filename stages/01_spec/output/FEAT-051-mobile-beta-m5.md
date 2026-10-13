# FEAT-051: Mobile beta milestone (M5)

**ID:** FEAT-051  
**Status:** Done  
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

- Flutter UI: `mobile/` — `HomeShell` (Identity · Verify · Chat smoke)
- Crypto: `IdentityFfiBridge` → Rust AEAD in production; M5 ships `FixtureIdentityFfi` for CI + store wiring proof (soft SDK gap documented)
- Persistence: `SecureSealedStore` (iOS Keychain / Android Keystore via `flutter_secure_storage`) mirrors `IdentityKeyStore` store_save/load/delete; ADR-001
- Network smoke: `ChatSmokeClient` → local `sovereign-node` REST (`/api/v1/messages`)

Data flow: unlock (PIN) → FFI seal → Keystore/Keychain save → load → unseal → verification + ciphertext-only chat smoke.

Dependencies: FEAT/TASK-044 (Done), FEAT/TASK-045 (Done; residuals #3/#4); ADR-001; FEAT-003/007; FEAT-011.

## Public APIs / UI Surfaces

- Installable Android APK (host/CI); iOS `--no-codesign` via CI (host Xcode soft gap)
- Identity screen: create/persist/restore sealed identity
- Verification screen (emoji/checksum/QR) on Verify tab
- Chat smoke screen against local node URL

Errors: `AEAD_FAILED`, `NOT_FOUND`, `BACKEND` — safe messages only.

## Security and Privacy

- Sealed blobs only in Keychain/Keystore; no Dart crypto libraries
- No PII in QA artifacts or device logs
- Soft gaps listed below; external audit is FEAT-046 → M6

## Soft SDK gaps (documented, not blockers for M5 testable)

| Gap | Path |
|-----|------|
| Host iOS build needs full Xcode.app | CI `ios-no-codesign` (FEAT-044) |
| Compiled Rust seal/unseal cdylib not linked in beta APK | `FixtureIdentityFfi` + `_config/ffi-flutter-identity.md`; replace before production unlock |
| Full Double Ratchet session UX | Chat smoke uses ciphertext REST path only |
| Desktop/web | Explicitly Out of M5 |

## Configuration, Limits, and TTLs

- Chat node URL default `http://127.0.0.1:8443` (local only)
- Smoke script: `./scripts/mobile_chat_smoke.sh` (`SOVEREIGN_NODE_URL`)

## Testing

- `cd mobile && flutter test` (identity store, chat mock, home shell, verification)
- Host APK: `./scripts/mobile_device_builds.sh android`
- Chat smoke: `./scripts/mobile_chat_smoke.sh`
- Evidence: `stages/03_verify/output/verify-notes-feat-051.md`

## Related Documents

- ADRs: ADR-001; `_config/ffi-flutter-identity.md`
- Sprint: Task 7.8 in `_config/sprints/13_SPRINT_7_TASKS.md`
- Prerequisites: FEAT/TASK-044, FEAT/TASK-045
- Changelog: Unreleased FEAT-051

## How to Operate / Debug

1. Build/install APK (or CI iOS artifact); open Identity → create with PIN → kill app → restore.
2. Verify tab: safety number / QR (live camera on device; simulate in CI).
3. Start local node; Chat tab or `./scripts/mobile_chat_smoke.sh`.
4. Never log PIN, sealed hex, or plaintext.
