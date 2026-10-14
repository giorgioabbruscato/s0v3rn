# TASK-081: Prekey upload identity signature and OPK consume auth

**ID:** TASK-081  
**Feature:** FEAT-078  
**Sprint:** security-audit-2026-10-14 P0  
**Priority:** Critical  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Require Ed25519 signature by the bundle’s identity key over canonical bundle bytes + `sovereign_id` before `INSERT OR REPLACE` on prekey upload, and block unauthenticated `consume_opk_id` — preventing key-directory poisoning and OPK exhaustion (security audit **SC-CRIT-002**; P1 rate buckets remain TASK-082 / Hunt H4).

## Acceptance Criteria

- [ ] `POST /api/v1/prekeys/upload` verifies Phase-4 `signature` (identity key) before replace; forge without key → `401`
- [ ] Reject identity_key / sovereign_id mismatch when registration binding exists
- [ ] `consume_opk_id` only honored on identity-signed upload (or move to separate authenticated claim)
- [ ] Clients continue to reject MITM via existing `verify_signatures` paths
- [ ] Audit refs: **[Critical] API1: Prekey upload overwrites arbitrary sovereign_id bundles**; **[Medium] API1: Unauthorized OPK consume via upload body**; security-audit **SC-CRIT-002**; Hunt H4
- [ ] Extends Done TASK-039; CHANGELOG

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

1. Align with TASK-022 client-side SPK verification — server must not accept unsigned directory writes.
2. Compose with TASK-078 if envelope also wraps upload.

## Test Plan

- Forged victim upload → `401`; signed → `201`
- Unsigned `consume_opk_id` → ignored/`401`

## Documentation Updates

- FEAT-039 / FEAT-078; Phase-4; CHANGELOG

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
