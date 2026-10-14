# TASK-104: Refuse lab SQLCipher key and ignore `.env`

**ID:** TASK-104  
**Feature:** FEAT-079  
**Sprint:** security-audit-2026-10-14 P0  
**Priority:** High  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Prevent accidental production use of the documented sample SQLCipher key and accidental commit of local env files: refuse start on known sample `db_key_hex` for non-lab profiles, require unique `SOVEREIGN_DB_KEY_HEX`, and add root `.gitignore` rules for `.env` / `.env.*` with `!.env.example`.

## Acceptance Criteria

- [x] Non-lab / public-bind profiles refuse start if `db_key_hex` equals the committed sample (or any documented lab fixture); error names the required env override
- [x] Unique `SOVEREIGN_DB_KEY_HEX` (or equivalent) required for non-lab; lab profile remains explicit and documented
- [x] Root `.gitignore` includes `.env`, `.env.*`, and `!.env.example` (and optionally `!.env*.example`); `git check-ignore -v .env` succeeds
- [x] Compose/smoke files that embed the lab key are labeled lab-only; docs warn to rotate if the lab key was ever bound on a reachable host
- [x] Audit refs: **SC-HIGH-003**; Secrets posture P0 (`.gitignore`); OWASP A02; companions TASK-084 secure defaults
- [x] FEAT/TASK docs + CHANGELOG cite FEAT-079 / TASK-104

## Scope

**In**

- `server/src/config.rs`, `server/src/main.rs`, `server/config/default.toml` validation
- Root `.gitignore`
- Lab-only notes in `_config/deployment.md` / Compose files that ship the sample key

**Out**

- Full TLS/bind fail-closed matrix (TASK-084)
- Real `.env.example` content (TASK-110)
- History rewrite / rotation of past commits (not required — no live leak found)

## Files and Crates

`server/src/config.rs`, `server/src/main.rs`, `.gitignore`, `_config/deployment.md`, `docker-compose*.yml` (labels only)

## Implementation Notes

1. Source: `stages/03_verify/output/security-audit-2026-10-14/00-executive-summary.md` P0 #2; `01-owasp-audit.md` SC-HIGH-003; `03-secrets-audit.md` Secrets P0.
2. Coordinate with TASK-084 (refuse public bind without auth/TLS); this task owns key + gitignore specifically.
3. Do not remove the sample key from lab defaults without an alternate documented lab path.
4. Landed: `node.lab` / `SOVEREIGN_LAB`; refuse `LAB_SAMPLE_DB_KEY_HEX` + `LAB_FEDERATION_DB_KEY_HEX` when `!lab`; default.toml and Compose remain lab-labeled.

## Test Plan

- Unit/integration: non-lab config with sample key → process exits non-zero
- Non-lab with random 32-byte hex → starts (other deps mocked as needed)
- Shell: `git check-ignore -v .env` matches rule

## Documentation Updates

- FEAT-079; `_config/deployment.md`; CHANGELOG Unreleased

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
