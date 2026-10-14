# TASK-079: Recovery vault guardian verification

**ID:** TASK-079  
**Feature:** FEAT-078  
**Sprint:** security-audit-2026-10-14 P0  
**Priority:** Critical  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Make recovery vault create/retrieve enforce a real guardian secret (hashed at create, timing-safe check on GET), and stop `INSERT OR REPLACE` overwrite of existing `vault_id` — closing Critical vault BOLA and High guardian-theater auth (security audit **SC-CRIT-003**).

## Acceptance Criteria

- [x] Create persists `SHA-256` or Argon2id of high-entropy `guardian_token` (never store plaintext token)
- [x] `GET /api/v1/recovery/vault/{vault_id}` requires token presentation; missing/wrong → `401`; correct → fragment once then `404` on replay
- [x] Duplicate `vault_id` create → `409`; original fragment remains (no OR REPLACE)
- [x] Prefer unguessable server-minted or ≥128-bit vault ids as defense in depth
- [x] Tests cover create/retrieve/wrong token/overwrite paths
- [x] Audit refs: **[Critical] API1: Recovery vault fragment retrievable by vault_id alone**; **[High] API2: Recovery guardian_token is presence-only**; **[Medium] API6: Recovery vault create overwrites existing vault_id**; security-audit **SC-CRIT-003**; Hunt H2
- [x] Extends Done TASK-041; FEAT/TASK + CHANGELOG

## Scope

**In**

- `server/src/api/recovery.rs`, `server/src/db.rs` vault schema/ops
- Constant-time compare (`ct_eq_32` / fixed-length digest XOR)

**Out**

- Full multi-guardian ceremony UI
- Capability middleware itself (TASK-078) — may compose with it

## Files and Crates

`server/src/api/recovery.rs`, `server/src/db.rs` (schema v3 `guardian_hash`), `server` tests

## Implementation Notes

1. Hash on create (`hash_guardian_token`); require `X-Sovereign-Guardian-Token` on GET; `INSERT` only → `409` on conflict.
2. Keep 24h TTL + single-take delete behavior from TASK-041.
3. Short client `vault_id` values are replaced with a server-minted 128-bit hex id.
4. Migration v3 drops unverifiable pre-hash vault rows.

## Test Plan

- Create with token A; GET without/with B → fail; with A → once
- Second POST same vault_id → `409`

## Documentation Updates

- FEAT-041 / FEAT-078 notes; CHANGELOG

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
