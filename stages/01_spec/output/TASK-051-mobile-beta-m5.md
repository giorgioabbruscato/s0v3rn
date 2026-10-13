# TASK-051: Sprint 7 Task 7.8 — Mobile beta (M5)

**ID:** TASK-051  
**Feature:** FEAT-051  
**Sprint:** Sprint 7  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Close roadmap milestone **M5 (Mobile Beta)**: ship Android + iOS testable beta builds that persist identity via Keychain/Keystore-backed `IdentityKeyStore`, exercise verification UI, and pass a core chat smoke—only after FEAT/TASK-044 and FEAT/TASK-045 acceptance (or documented waivers).

## Acceptance Criteria

- [ ] FEAT/TASK-044 (device builds) is Done, or residual build gaps are waived with linked issues and a recorded host/CI path
- [ ] FEAT/TASK-045 (verification manual QA) is Done, or remaining checklist items are waived with linked issues (no PII in study artifacts)
- [ ] `mobile/` installs and launches on Android and iOS (real device or device farm); evidence linked from sprint/verify notes
- [ ] **IdentityKeystore mobile wiring:** iOS Keychain and Android Keystore backends implement `IdentityKeyStore` (via FFI/plugins per ADR-001 / `_config/ffi-flutter-identity.md`); seal → save → load → unseal round-trip works on device; app restart retains identity
- [ ] Verification UI usable on device (safety number / QR path) without Dart cryptography
- [ ] Core 1:1 chat smoke passes against a local or documented test `sovereign-node` (send + receive encrypted message)
- [ ] Roadmap M5 success criteria met: “iOS + Android testable” (`_config/phases/06_IMPLEMENTATION_ROADMAP.md`)
- [ ] Desktop Tauri and emergency web clients explicitly deferred (Out); no claim they are part of M5
- [ ] FEAT-051 / TASK-051 docs promoted after review; CHANGELOG Unreleased cites FEAT-051 when implementation lands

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

- `mobile/` (Flutter app, platform channels / plugins for Keystore & Keychain)
- FFI bridge aligned with `_config/ffi-flutter-identity.md`
- `crates/sovereign-storage` (`IdentityKeyStore` trait; mobile backend glue as designed)
- `crates/sovereign-crypto` (seal/unseal only; no keyring)
- `stages/03_verify/output/` or sprint notes for M5 evidence
- `_config/features/FEAT-051-mobile-beta-m5.md`, `_config/tasks/TASK-051-mobile-beta-m5.md`

## Implementation Notes

1. Block on 044–045 Done or explicit waivers with issue URLs in FEAT-051 Related Documents / verify-notes.
2. Implement mobile store backends that satisfy `IdentityKeyStore` without putting crypto in Dart (ADR-001).
3. Wire unlock → seal/unseal → store_save/load/delete FFI surface from `_config/ffi-flutter-identity.md`.
4. Reuse FEAT-011 verification screens; replace stubs with FFI bridge where ready.
5. Document chat smoke steps (node URL, two devices or device + emulator pair).
6. Prefer real devices for Keystore/Keychain acceptance; document any CI simulator limitations.

## Test Plan

- TDD for store FFI helpers / platform channel mocks first where applicable
- Unit: sealed blob round-trip through mobile store abstraction
- Integration/device: install, unlock, kill app, restore identity
- Manual: verification QA handoff from TASK-045; chat smoke checklist
- `flutter test`; architecture/docs gates before Done

## Documentation Updates

- Promote FEAT-051 / TASK-051 after human review
- Update `_config/ffi-flutter-identity.md` if FFI names or error codes change
- Mark Sprint 7 Task 7.8 items when complete
- CHANGELOG Unreleased → FEAT-051 on implementation (not on pure spec promote)

## Definition of Done

- [ ] Code (including IdentityKeystore mobile wiring)
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` / FFI docs with examples, errors, security notes
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
- [ ] Prerequisite acceptance encoded: 044–045 → 051
