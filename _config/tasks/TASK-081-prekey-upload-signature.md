# TASK-081: Prekey upload identity signature and OPK consume auth

**ID:** TASK-081  
**Feature:** FEAT-078  
**Sprint:** security-audit-2026-10-14 P0  
**Priority:** Critical  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Require Ed25519 signature by the bundle’s identity key over canonical bundle bytes + `sovereign_id` before `INSERT OR REPLACE` on prekey upload, and block unauthenticated `consume_opk_id` — preventing key-directory poisoning and OPK exhaustion (security audit **SC-CRIT-002**; P1 rate buckets remain TASK-082 / Hunt H4).

## Acceptance Criteria

- [x] `POST /api/v1/prekeys/upload` verifies Phase-4 `signature` (identity key) before replace; forge without key → `401`
- [x] Reject identity_key / sovereign_id mismatch when registration binding exists
- [x] `consume_opk_id` only honored on identity-signed upload (or move to separate authenticated claim)
- [x] Clients continue to reject MITM via existing `verify_signatures` paths
- [x] Audit refs: **[Critical] API1: Prekey upload overwrites arbitrary sovereign_id bundles**; **[Medium] API1: Unauthorized OPK consume via upload body**; security-audit **SC-CRIT-002**; Hunt H4
- [x] Extends Done TASK-039; CHANGELOG

## Scope

**In**

- `server/src/api/prekeys.rs`, verify helpers (crypto crate)
- Upload body `signature` field

**Out**

- Prekey rate-bucket redesign (TASK-082)
- Public download policy change (may remain intentional)

## Files and Crates

`server/src/api/prekeys.rs`, `crates/sovereign-crypto`, `server` tests

## Implementation Notes

1. Canonical: `UPLOAD|{sovereign_id}|{sha256(bundle_json)}|{consume_opk_id|-}`.
2. `identity_key` (hex) must match `verifying_key_from_public_id(sovereign_id)`; prior bundle replace requires same identity.
3. `consume_opk_id` applied only after signature verifies.
4. Client SPK `verify_signatures` unchanged (TASK-022).

## Test Plan

- Forged victim upload → `401`; signed → `201`
- Unsigned `consume_opk_id` → ignored/`401`

## Documentation Updates

- FEAT-039 / FEAT-078; Phase-4; CHANGELOG

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
