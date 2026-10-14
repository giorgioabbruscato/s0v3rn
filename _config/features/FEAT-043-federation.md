# FEAT-043: Federation handshake, relay, and user lookup

**ID:** FEAT-043  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Federation handshake, relay, and user lookup. Sprint 6 Task 6.8.

## Behavior

handshake with DPA; relay; lookup home server.

## Architecture

`server/` modular monolith; modules wired via `AppState` in `main.rs`.

## Public APIs / UI Surfaces

See `server/src/api/federation.rs`.

## Security and Privacy

Encrypted blobs only; AEAD for sensitive DB columns (SQLCipher soft-gap: portable bundled SQLite + app-level seal). No PII logs. Peer admit requires TASK-085 allow-list + signed challenge (not DPA alone).

## Configuration, Limits, and TTLs

TOML + `SOVEREIGN_*` env; message TTL configurable; recovery vault 24h hard; prekey rate 100/min.

## Testing

`cargo test -p server`; integration oneshots for REST.

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Sprint: `_config/sprints/12_SPRINT_6_TASKS.md` Task 6.8
- Tasks: TASK-043
- Changelog: FEAT-043

## How to Operate / Debug

`sovereign-node server/config/default.toml` — REST :8443, gRPC :8444. Soft gap: terminate TLS 1.3 in front of gRPC for production.
