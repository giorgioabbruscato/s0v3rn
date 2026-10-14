# TASK-080: Message retrieve/delete object authorization

**ID:** TASK-080  
**Feature:** FEAT-078  
**Sprint:** security-audit-2026-10-14 P0  
**Priority:** Critical  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Stop treating `swarm_id` / `message_id` secrecy as ACL: require capability proofs (swarm-bound fetch token or device key; Phase-4 `deletion_signature`) on message retrieve and delete so ciphertext cannot be listed or erased by arbitrary callers (security audit **SC-CRIT-001** / PRIV-009).

## Acceptance Criteria

- [ ] `GET /api/v1/messages/by-swarm/{swarm_id}` rejects callers without a capability bound to that swarm (`403`/`404`, not ciphertext)
- [ ] `DELETE /api/v1/messages/{message_id}` requires `deletion_signature` (or single-use delete token) verifying a key authorized at store time
- [ ] Store path records enough binding material for later delete/retrieve proofs
- [ ] Tests: identity A stores; B cannot list/delete A’s messages; A with valid proof can
- [ ] Audit refs: **[Critical] API1: Message ciphertext readable by swarm_id without ownership check**; **[Critical] API1: Message delete without deletion capability**; security-audit **SC-CRIT-001**; PRIV-009; Hunt H1
- [ ] Extends Done TASK-038; depends on TASK-078 middleware patterns; CHANGELOG

## Scope

**In**

- `server/src/api/messages.rs`, DB message row metadata as needed
- Phase-4 `deletion_signature` alignment

**Out**

- Rate/TTL/size caps (TASK-082)
- Client-side UX for signing deletes (server enforces first)

## Files and Crates

`server/src/api/messages.rs`, `server/src/db.rs`, `server` tests

## Implementation Notes

1. Do not treat UUID/swarm_id knowledge as authorization.
2. Prefer composing with TASK-078 signed envelope; deletion may be a dedicated signed field per Phase-4.
3. Endpoints: `GET .../by-swarm/{swarm_id}`, `DELETE .../{message_id}`.

## Test Plan

- Integration BOLA matrix (A vs B)
- Delete without/wrong/correct signature

## Documentation Updates

- FEAT-038 / FEAT-078; Phase-4 path notes; CHANGELOG

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
