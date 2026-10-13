# FEAT-037: SQLite schema, migrations, AEAD column seal, TTL cleanup

**ID:** FEAT-037  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

SQLite schema, migrations, AEAD column seal, TTL cleanup. Sprint 6 Task 6.2.

## Behavior

Db::open migrate; seal sensitive columns; hourly cleanup_expired.

## Architecture

`server/` modular monolith; modules wired via `AppState` in `main.rs`.

## Public APIs / UI Surfaces

See `server/src/db.rs`.

## Security and Privacy

Encrypted blobs only; AEAD for sensitive DB columns (SQLCipher soft-gap: portable bundled SQLite + app-level seal). No PII logs.

## Configuration, Limits, and TTLs

TOML + `SOVEREIGN_*` env; message TTL configurable; recovery vault 24h hard; prekey rate 100/min.

## Testing

`cargo test -p server`; integration oneshots for REST.

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Sprint: `_config/sprints/12_SPRINT_6_TASKS.md` Task 6.2
- Tasks: TASK-037
- Changelog: FEAT-037

## How to Operate / Debug

`sovereign-node server/config/default.toml` — REST :8443, gRPC :8444. Soft gap: terminate TLS 1.3 in front of gRPC for production.
