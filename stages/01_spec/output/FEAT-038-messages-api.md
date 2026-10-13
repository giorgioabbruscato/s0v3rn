# FEAT-038: Message store/retrieve/delete REST API

**ID:** FEAT-038  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Message store/retrieve/delete REST API. Sprint 6 Task 6.3.

## Behavior

POST /api/v1/messages; GET by-swarm; DELETE by id.

## Architecture

`server/` modular monolith; modules wired via `AppState` in `main.rs`.

## Public APIs / UI Surfaces

See `server/src/api/messages.rs`.

## Security and Privacy

Encrypted blobs only; AEAD for sensitive DB columns (SQLCipher soft-gap: portable bundled SQLite + app-level seal). No PII logs.

## Configuration, Limits, and TTLs

TOML + `SOVEREIGN_*` env; message TTL configurable; recovery vault 24h hard; prekey rate 100/min.

## Testing

`cargo test -p server`; integration oneshots for REST.

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Sprint: `_config/sprints/12_SPRINT_6_TASKS.md` Task 6.3
- Tasks: TASK-038
- Changelog: FEAT-038

## How to Operate / Debug

`sovereign-node server/config/default.toml` — REST :8443, gRPC :8444. Soft gap: terminate TLS 1.3 in front of gRPC for production.
