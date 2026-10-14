# FEAT-039: Pre-key upload/download with rate limiting

**ID:** FEAT-039  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Pre-key upload/download with rate limiting. Sprint 6 Task 6.4.

## Behavior

GET/POST prekeys; 100/min rate; OPK consume. Upload requires identity-signed Phase-4 `signature` over canonical upload bytes; `identity_key` must match `sovereign_id` (TASK-081 / SC-CRIT-002).

## Architecture

`server/` modular monolith; modules wired via `AppState` in `main.rs`.

## Public APIs / UI Surfaces

See `server/src/api/prekeys.rs`.

## Security and Privacy

Encrypted blobs only; AEAD for sensitive DB columns (SQLCipher). Unsigned/forged directory writes and unauthenticated `consume_opk_id` rejected. Client SPK `verify_signatures` still required. No PII/signature logs.

## Configuration, Limits, and TTLs

TOML + `SOVEREIGN_*` env; message TTL configurable; recovery vault 24h hard; prekey rate 100/min.

## Testing

`cargo test -p server`; integration oneshots for REST.

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Sprint: `_config/sprints/12_SPRINT_6_TASKS.md` Task 6.4
- Tasks: TASK-039
- Changelog: FEAT-039

## How to Operate / Debug

`sovereign-node server/config/default.toml` — REST :8443, gRPC :8444. Soft gap: terminate TLS 1.3 in front of gRPC for production.
