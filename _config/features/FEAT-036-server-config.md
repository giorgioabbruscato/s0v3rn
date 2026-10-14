# FEAT-036: Server binary, TOML config, env overrides, health

**ID:** FEAT-036  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Server binary, TOML config, env overrides, health. Sprint 6 Task 6.1.

## Behavior

sovereign-node loads TOML; SOVEREIGN_* env; /health; auto node id.

## Architecture

`server/` modular monolith; modules wired via `AppState` in `main.rs`.

## Public APIs / UI Surfaces

See `server/src/config.rs, main.rs, config/default.toml`.

## Security and Privacy

Encrypted blobs only; AEAD for sensitive DB columns (SQLCipher soft-gap: portable bundled SQLite + app-level seal). No PII logs.

## Configuration, Limits, and TTLs

TOML + `SOVEREIGN_*` env; message TTL configurable; recovery vault 24h hard; prekey rate 100/min.

## Testing

`cargo test -p server`; integration oneshots for REST.

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Sprint: `_config/sprints/12_SPRINT_6_TASKS.md` Task 6.1
- Tasks: TASK-036
- Changelog: FEAT-036

## How to Operate / Debug

`sovereign-node server/config/default.toml` — REST/gRPC default to `127.0.0.1` (TASK-084). Non-lab public binds require `http.tls_terminated` (reverse-proxy TLS+HSTS) and `grpc_tls.require` mTLS. Federation defaults off until TASK-085.
