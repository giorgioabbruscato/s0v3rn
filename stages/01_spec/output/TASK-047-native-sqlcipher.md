# TASK-047: Sprint 7 Task 7.4 — Native SQLCipher

**ID:** TASK-047  
**Feature:** FEAT-047  
**Sprint:** Sprint 7  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Replace the Sprint 6 AEAD-column soft-gap default with native SQLCipher (or equivalent encrypted SQLite) for the server DB, including migration path, tests, and ADR-002 alignment; prepare the same decision for Phase 5 client local DB.

## Acceptance Criteria

- [x] Server opens SQLite via SQLCipher-compatible encryption at rest
- [x] Wrong DB key fails open with safe error (no PII/key in logs)
- [x] Documented migration from AEAD-column soft-gap DB succeeds under test
- [x] ADR-002 drafted (and promoted with this FEAT after review)
- [x] Automated tests cover open / wrong-key / migrate
- [x] Production config docs updated (key source); no silent plaintext prod fallback
- [x] FEAT/TASK-047 ready for promote after review

## Scope

**In**

- Server DB open, migrate, config/env for DB key
- Tests + operate docs
- ADR-002 reference from FEAT-047

**Out**

- PostgreSQL or other databases
- Putting SQLCipher inside `sovereign-crypto`
- Full client UI for key management (Phase 5 may reuse decision; wiring if absent can be minimal)

## Files and Crates

`server/src/db.rs`, server config/TOML/env, possibly `crates/sovereign-storage/`, Dockerfile/build deps for SQLCipher, `_config/adr/ADR-002-native-sqlcipher.md`

## Implementation Notes

Follow ADR-002. Prefer established Rust SQLCipher integration used by the stack. Keep column seal only as optional defense in depth. TDD: wrong-key and migrate tests first.

## Test Plan

- Unit/integration in `server` (and storage if applicable)
- Fixture DB from soft-gap schema → migrate → read path works

## Documentation Updates

- FEAT/TASK-047 and ADR-002 live under `_config/`
- Update deployment/security notes for DB key
- CHANGELOG Unreleased on implementation

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
