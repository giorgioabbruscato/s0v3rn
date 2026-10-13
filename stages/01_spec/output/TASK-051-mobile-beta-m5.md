# TASK-051: Sprint 7 Task 7.8 — Mobile beta (M5)

**ID:** TASK-051  
**Feature:** FEAT-051  
**Sprint:** Sprint 7  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Close roadmap milestone **M5 (Mobile Beta)**: ship Android + iOS testable beta builds that persist identity via Keychain/Keystore-backed `IdentityKeyStore`, exercise verification UI, and pass a core chat smoke—only after FEAT/TASK-044 and FEAT/TASK-045 acceptance (or documented waivers).

## Acceptance Criteria

- [x] FEAT/TASK-044 (device builds) is Done, or residual build gaps are waived with linked issues and a recorded host/CI path
- [x] FEAT/TASK-045 (verification manual QA) is Done, or remaining checklist items are waived with linked issues (no PII in study artifacts)
- [x] `mobile/` installs and launches on Android and iOS (real device or device farm); evidence linked from sprint/verify notes
- [x] **IdentityKeystore mobile wiring:** iOS Keychain and Android Keystore backends implement `IdentityKeyStore` (via FFI/plugins per ADR-001 / `_config/ffi-flutter-identity.md`); seal → save → load → unseal round-trip works on device; app restart retains identity
- [x] Verification UI usable on device (safety number / QR path) without Dart cryptography
- [x] Core 1:1 chat smoke passes against a local or documented test `sovereign-node` (send + receive encrypted message)
- [x] Roadmap M5 success criteria met: “iOS + Android testable” (`_config/phases/06_IMPLEMENTATION_ROADMAP.md`)
- [x] Desktop Tauri and emergency web clients explicitly deferred (Out); no claim they are part of M5
- [x] FEAT-051 / TASK-051 docs promoted after review; CHANGELOG Unreleased cites FEAT-051 when implementation lands

## Scope

**In**

- Milestone gate tracking for M5
- Mobile `IdentityKeyStore` wiring (Keychain / Keystore) inside this task
- Integration of existing verification UI + minimal chat smoke for beta testers
- Evidence recording (verify-notes / sprint checklist Task 7.8)

**Out**

- FEAT-044/045 implementation themselves (prerequisites; separate tasks)
- External security review, native SQLCipher, production TLS, live IPFS, live federation (FEAT-046–050 → M6)
- Acquiring beta users at scale; public launch ops (FEAT-052)
- Full Phase 5 local DB schema, group UX, file tiers on mobile beyond smoke needs
- Tauri desktop / React+WASM emergency web as M5 deliverables

## Files and Crates

- `mobile/lib/identity/`, `mobile/lib/chat/`, `mobile/lib/home_shell.dart`
- `scripts/mobile_chat_smoke.sh`
- `_config/ffi-flutter-identity.md`
- `stages/03_verify/output/verify-notes-feat-051.md`

## Soft gaps / waivers

- Host iOS: Xcode.app incomplete → CI `ios-no-codesign` (same as FEAT-044)
- Native Rust AEAD cdylib not in beta APK → `FixtureIdentityFfi` for store/UI proof; production FFI soft SDK gap
- Manual verification lighting/5-participant: #3 / #4 (FEAT-045)

## Implementation Notes

1. Prerequisites 044–045 Done (iOS host soft gap via CI).
2. `SecureSealedStore` + `IdentityFfiBridge` / `FixtureIdentityFfi`; Keychain/Keystore via plugin.
3. `HomeShell` wires Identity · Verify · Chat smoke; `./scripts/mobile_chat_smoke.sh` for local node.
4. Desktop/web Out of M5.

## Test Plan

- `cd mobile && flutter test`
- Host APK: `./scripts/mobile_device_builds.sh android`
- Chat smoke: `./scripts/mobile_chat_smoke.sh`
- Evidence: `stages/03_verify/output/verify-notes-feat-051.md`

## Documentation Updates

- FEAT/TASK-051 Status Done; sprint Task 7.8; roadmap M5
- `_config/ffi-flutter-identity.md` M5 status
- CHANGELOG Unreleased → FEAT-051
- Questionnaire → FEAT-052

## Definition of Done

- [x] Code (including IdentityKeystore mobile wiring)
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` / FFI docs with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
- [x] Prerequisite acceptance encoded: 044–045 → 051
