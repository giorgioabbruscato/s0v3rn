# TASK-086: API inventory reconciliation and OpenAPI

**ID:** TASK-086  
**Feature:** FEAT-078  
**Sprint:** none (audit remediation)  
**Priority:** Medium  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Reconcile Phase-4 / FEAT specs with the live Axum router: publish OpenAPI generated from deployed routes, mark unimplemented GDPR/signature items explicitly Wave-B or implement stubs with auth, and fix path drift (`by-swarm` vs Phase-4) so operators and audits share one inventory.

## Acceptance Criteria

- [x] OpenAPI (or equivalent) lists exactly deployed REST routes; CI fails on router/spec drift
- [x] Phase-4 / FEAT docs updated: either implement `deletion_signature`, prekey `signature`, GDPR `GET /user/data` (+ portability/consent) or mark **not shipped** with Wave-B owners
- [x] Document live path `GET /api/v1/messages/by-swarm/{swarm_id}` vs Phase-4 `GET /api/v1/messages/{swarm_id}` (redirect or spec update)
- [x] Note absence of GraphQL/webhooks/`sovereign-api` crate; no false inventory
- [x] Audit refs: **[Medium] API9: Spec/inventory drift — signatures & GDPR routes missing**; **[Info] API9: No GraphQL / webhooks / OpenAPI; path drift from Phase-4**
- [x] Related: TASK-063 (legal/GDPR docs), FEAT-038–043 Done APIs; CHANGELOG

## Scope

**In**

- OpenAPI generation or hand-maintained spec + CI check
- Doc updates under `_config/phases/`, FEAT status notes
- Optional thin GDPR route stubs only if in-scope for Wave-B decision

**Out**

- Full GDPR export implementation (may be separate FEAT under TASK-063)
- Implementing auth controls themselves (TASK-078–081)

## Files and Crates

`server/openapi.yaml`, `scripts/check_openapi_routes.py`, `_config/api-inventory.md`, `_config/phases/04_PHASE_4_SERVER_DATABASE.md`, `.github/workflows/security-scans.yml`

## Implementation Notes

1. Hand-maintained OpenAPI matched to Axum `.route` via `check_openapi_routes.py` (no utoipa dep).
2. `deletion_signature` / prekey `signature` already shipped (TASK-080/081); OpenAPI documents them.
3. `GET /user/data` / consent withdraw remain **not shipped**; DSAR erase/export + client mnemonic (TASK-105 / FEAT-063).
4. Path drift: Phase-4 updated to declare `by-swarm` as live; no redirect alias.

## Test Plan

- [x] `python3 scripts/check_openapi_routes.py` — 17 operations match
- [x] Wired into `docs_site_dry_run.sh` + `security-scans` workflow job

## Documentation Updates

- Phase-4, FEAT-078, FEAT-063 cross-links; `_config/api-inventory.md`; CHANGELOG

## Definition of Done

- [x] Code (spec/CI) and/or docs-only disposition recorded
- [x] Tests (Red-Green-Refactor complete) — drift check automated
- [x] Coverage meets harness thresholds — N/A for docs-only parts
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes — as applicable
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
