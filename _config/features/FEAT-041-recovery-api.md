# FEAT-041: Recovery vault API with 24h TTL

**ID:** FEAT-041  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Recovery vault API with 24h TTL. Sprint 6 Task 6.6.

## Behavior

POST/GET vault; guardian token (≥16 chars) hashed at rest (SHA-256); single retrieve delete. Retrieve requires `X-Sovereign-Guardian-Token`. Duplicate `vault_id` → `409`. Weak client ids are server-minted (128-bit hex). Hardened in TASK-079 (SC-CRIT-003).

## Architecture

`server/` modular monolith; modules wired via `AppState` in `main.rs`.

## Public APIs / UI Surfaces

See `server/src/api/recovery.rs`.

## Security and Privacy

Encrypted blobs only; AEAD for sensitive DB columns (SQLCipher). Guardian token never stored plaintext; constant-time verify on GET. No PII/token logs.

## Configuration, Limits, and TTLs

TOML + `SOVEREIGN_*` env; message TTL configurable; recovery vault 24h hard; prekey rate 100/min.

## Testing

`cargo test -p server`; integration oneshots for REST.

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Sprint: `_config/sprints/12_SPRINT_6_TASKS.md` Task 6.6
- Tasks: TASK-041
- Changelog: FEAT-041

## How to Operate / Debug

`sovereign-node server/config/default.toml` — REST :8443, gRPC :8444. Soft gap: terminate TLS 1.3 in front of gRPC for production.
