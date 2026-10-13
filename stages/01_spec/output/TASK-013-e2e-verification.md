# TASK-013: Connect keys to verification UI with cross-platform golden vectors

**ID:** TASK-013  
**Feature:** FEAT-013  
**Sprint:** Sprint 2  
**Status:** Done  

## Goal

Close Sprint 2 Task 2.5: wire key fixtures → safety numbers → Flutter verification UI with shared golden vectors proving emoji match across platforms; record iOS/Android build checks and a manual QA checklist for camera/user testing.

## Acceptance Criteria

- [x] Golden safety vectors generated/validated from `sovereign-crypto` `SafetyNumber`
- [x] Flutter bridge uses vectors; widget/integration test shows verified status for matching pair
- [x] QR path still works with vector keys
- [x] Manual checklist for camera lighting + 5-user study documented
- [x] Attempt iOS/Android release builds when SDK available (note skip if missing)
- [x] Gates + CHANGELOG pass

## Scope

**In:** vectors asset, Flutter bridge, tests, QA checklist doc, FEAT/TASK-013  
**Out:** Real camera CI, paid user study execution

## Files and Crates

`crates/sovereign-crypto/tests/safety_vectors.rs`, `mobile/assets/safety_vectors.json`, `mobile/lib/verification/rust_vector_bridge.dart`, `_config/verification-qa-checklist.md`

## Implementation Notes

1. Deterministic Ed25519 verifying keys from fixed seeds via Identity::from_master_entropy
2. Export base64url keys + emoji + digits JSON
3. Flutter embeds/loads JSON for offline tests

## Test Plan

Rust + Flutter tests; optional platform builds.

## Documentation Updates

Promote FEAT/TASK-013; CHANGELOG; notes.

## Definition of Done

- [x] Code / Tests / Coverage / Docs / CHANGELOG / gates
