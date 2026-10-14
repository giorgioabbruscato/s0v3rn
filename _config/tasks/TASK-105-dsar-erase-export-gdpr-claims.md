# TASK-105: DSAR erase/export and GDPR claim alignment

**ID:** TASK-105  
**Feature:** FEAT-079  
**Sprint:** security-audit-2026-10-14 P0  
**Priority:** High  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Close hosted-beta blockers for Art. 15/20/17 engineering claims: implement erase/export-by-proof covering messages, prekeys, swarm assignments, OPKs, and push unregister; define a DSAR operator runbook; and stop premature GDPR/JSON-export ✅ claims while counsel [#8] remains open.

## Acceptance Criteria

- [x] Authenticated erase-by-proof (identity/capability) removes or tombstones node-held rows for a subject: messages (policy-scoped), prekeys, used OPKs, swarm_assign, and push unregister — not message-id secrecy alone
- [x] Access/portability: either Phase-4-aligned export-by-proof APIs (`GET /user/data`, portability) **or** docs explicitly scope export as client-only mnemonic/sealed backup with no operator Art. 15/20 completeness claim
- [x] Operator DSAR runbook exists (steps, proofs required, retention of erasure evidence without new PII registry)
- [x] `_config/project-overview.md` (and related marketing/docs) no longer mark GDPR/FADP/portability/erasure as ✅ while APIs/counsel incomplete; point to counsel [#8] and this task
- [x] Audit refs: **SC-HIGH-007**, **SC-HIGH-008**, **SC-HIGH-009**; PRIV-001, PRIV-002, PRIV-003; PRIV-009 addressed via TASK-078/080 authz
- [x] Gate: hosted-beta / store “delete my data” / Art. 15–20 marketing blocked until Done + counsel path clear
- [x] FEAT/TASK docs + CHANGELOG cite FEAT-079 / TASK-105

## Scope

**In**

- `server/src/api/` DSAR/erase routes or documented non-shipment
- `server/src/db.rs`, `server/src/push.rs` fan-out delete
- Operator runbook under `_config/` or `docs/`
- Claim alignment in `_config/project-overview.md` and Phase-4 notes

**Out**

- Legal opinion / counsel sign-off (human [#8] / FEAT-063)
- Backup re-delete-on-restore (P2 PRIV-010)
- Capability middleware itself (TASK-078) — erase must compose with it

## Files and Crates

`server/src/api/dsar.rs`, `server/src/db.rs`, `server/src/push.rs`, `_config/project-overview.md`, `_config/privacy/dsar-operator-runbook.md`, tests

## Implementation Notes

1. `POST /api/v1/dsar/erase` + `GET /api/v1/dsar/export` with capability PoP.
2. Export scoped as node-held opaque rows; Art. 20 completeness = client mnemonic (runbook + overview).
3. Push register accepts optional `owner_public_id` for unregister fan-out.

## Test Plan

- Integration: subject A erase does not remove B’s prekeys/messages; A’s prekeys/swarm/push gone
- Export-by-proof returns only authorized rows (or docs test that client-only scope is documented)
- Doc check: overview has no false ✅ for incomplete DSAR

## Documentation Updates

- FEAT-079; FEAT-063 cross-link; Phase-4; CHANGELOG; DSAR runbook

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
