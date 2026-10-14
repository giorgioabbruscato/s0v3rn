# TASK-086: API inventory reconciliation and OpenAPI

**ID:** TASK-086  
**Feature:** FEAT-078  
**Sprint:** none (audit remediation)  
**Priority:** Medium  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Reconcile Phase-4 / FEAT specs with the live Axum router: publish OpenAPI generated from deployed routes, mark unimplemented GDPR/signature items explicitly Wave-B or implement stubs with auth, and fix path drift (`by-swarm` vs Phase-4) so operators and audits share one inventory.

## Acceptance Criteria

- [ ] OpenAPI (or equivalent) lists exactly deployed REST routes; CI fails on router/spec drift
- [ ] Phase-4 / FEAT docs updated: either implement `deletion_signature`, prekey `signature`, GDPR `GET /user/data` (+ portability/consent) or mark **not shipped** with Wave-B owners
- [ ] Document live path `GET /api/v1/messages/by-swarm/{swarm_id}` vs Phase-4 `GET /api/v1/messages/{swarm_id}` (redirect or spec update)
- [ ] Note absence of GraphQL/webhooks/`sovereign-api` crate; no false inventory
- [ ] Audit refs: **[Medium] API9: Spec/inventory drift — signatures & GDPR routes missing**; **[Info] API9: No GraphQL / webhooks / OpenAPI; path drift from Phase-4**
- [ ] Related: TASK-063 (legal/GDPR docs), FEAT-038–043 Done APIs; CHANGELOG

## Scope

**In**

- OpenAPI generation or hand-maintained spec + CI check
- Doc updates under `_config/phases/`, FEAT status notes
- Optional thin GDPR route stubs only if in-scope for Wave-B decision

**Out**

- Full GDPR export implementation (may be separate FEAT under TASK-063)
- Implementing auth controls themselves (TASK-078–081)

## Files and Crates

`server/src/api/`, OpenAPI artifact (e.g. `server/openapi.yaml` or utoipa), `_config/phases/04_PHASE_4_SERVER_DATABASE.md`, CI workflow

## Implementation Notes

1. Prefer generating from Axum routes to avoid second drift source.
2. Signature fields should point at TASK-080/081 as the implementation owners.
3. GDPR routes: coordinate with FEAT-063 rather than inventing plaintext export that breaks E2EE.

## Test Plan

- CI: spec path list == router path list
- Doc review gate in `check_documentation.py` if applicable

## Documentation Updates

- Phase-4, FEAT-078, FEAT-063 cross-links; CHANGELOG

## Definition of Done

- [ ] Code (spec/CI) and/or docs-only disposition recorded
- [ ] Tests (Red-Green-Refactor complete) — drift check automated
- [ ] Coverage meets harness thresholds — N/A for docs-only parts
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes — as applicable
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
