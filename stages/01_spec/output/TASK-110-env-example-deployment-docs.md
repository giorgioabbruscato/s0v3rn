# TASK-110: Align `.env.example` and deployment docs

**ID:** TASK-110  
**Feature:** FEAT-079  
**Sprint:** security-audit-2026-10-14 P1  
**Priority:** Medium  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Remove stale deployment guidance: either add a real `.env.example` with `SOVEREIGN_*` placeholders only, or delete `cp .env.example` / obsolete `NODE_PRIVATE_KEY` / Grafana-default-credentials paths from `_config/deployment.md`, and keep lab keys out of copy-paste production Compose examples.

## Acceptance Criteria

- [ ] `_config/deployment.md` (and README self-host paths) match reality: TOML + `SOVEREIGN_*` env — no instructions to copy a missing `.env.example` unless the file exists
- [ ] If `.env.example` is added: placeholders only (never real keys); listed in `!.env.example` gitignore exception from TASK-104
- [ ] Production-oriented Compose examples do not embed the lab `db_key_hex` / sample `SOVEREIGN_DB_KEY_HEX` without a loud lab-only banner and non-prod profile
- [ ] Stale `NODE_PRIVATE_KEY` / unrelated Grafana credential copy-paste paths removed or clearly out-of-scope
- [ ] Audit refs: Secrets P1 docs gap; executive summary P1 #10; companion TASK-104
- [ ] FEAT/TASK docs + CHANGELOG cite FEAT-079 / TASK-110

## Scope

**In**

- `_config/deployment.md`, root/README self-host snippets, optional `.env.example`
- Compose file comments/banners for lab keys

**Out**

- Config fail-closed implementation (TASK-104 / TASK-084)
- CI secret scanning (TASK-108)

## Files and Crates

`_config/deployment.md`, `.env.example` (optional), `docker-compose*.yml`, `README.md` / `docs/self-host-quickstart.md` as applicable

## Implementation Notes

1. Source: `security-audit-2026-10-14/03-secrets-audit.md` P1 docs alignment.
2. Prefer one source of truth: either env-example **or** pure TOML docs — not both conflicting.
3. Depends on TASK-104 gitignore exception if adding `.env.example`.

## Test Plan

- Doc grep: no `cp .env.example` unless file present
- Manual: follow quickstart on clean clone without inventing missing files

## Documentation Updates

- FEAT-079; deployment/quickstart; CHANGELOG

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
