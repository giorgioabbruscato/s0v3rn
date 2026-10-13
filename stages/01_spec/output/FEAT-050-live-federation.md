# FEAT-050: Live multi-node federation

**ID:** FEAT-050  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

FEAT-043 implemented federation handshake, relay, and lookup against in-process/test doubles, with a soft gap for live multi-node TLS mesh. M6 needs proof that ≥2 live `sovereign-node` instances federate (handshake/relay/lookup) under a compose topology, TLS-aware, with no PII logs.

## Behavior

Happy path: compose (or equivalent) runs ≥2 `sovereign-node` instances; federation handshake succeeds with DPA; relay and home-server lookup work across nodes; tests or documented smoke script exercise the path; TLS-aware (works with FEAT-048 production path or documented test TLS).

Edge cases:

- Peer down → timeout/retry per existing policy; clear errors.
- TLS mismatch → fail safely; no cleartext fallback on public compose profiles.
- Lookup miss → not-found without leaking user PII.

## Architecture

Extends `server/src/api/federation.rs` (FEAT-043) and gRPC node APIs (FEAT-042). Compose multi-node topology; optional dependency on FEAT-048 for TLS-aware smoke. No PII in federation logs.

## Public APIs / UI Surfaces

- Existing federation REST/gRPC surfaces exercised live
- Compose service names / env for peer addresses
- Smoke/integration test entrypoint documented

## Security and Privacy

- TLS-aware federation; no PII in logs.
- Encrypted blobs only at rest (with FEAT-047 when promoted).
- Do not log recovery material or message plaintext.

## Configuration, Limits, and TTLs

- Peer list / seed nodes via TOML/env
- Existing TTLs and rate limits unchanged unless compose needs higher test limits (document)

## Testing

- Integration/smoke: ≥2 live nodes handshake, relay, lookup
- Automate in CI if feasible; otherwise document compose + script in verify-notes

## Related Documents

- ADRs: `_config/architecture-decisions.md` (TLS / federation)
- Phase / sprint: `_config/sprints/13_SPRINT_7_TASKS.md` Task 7.7
- Tasks: TASK-050
- Related: FEAT-043, FEAT-042, FEAT-048
- Changelog: Unreleased item referencing FEAT-050 (on implementation)

## How to Operate / Debug

1. `docker compose` (or documented) up two nodes; run federation smoke.
2. On failure, check peer URLs, TLS certs, and DPA handshake logs (redact secrets).
3. Prefer FEAT-048 TLS profile for production-like smoke.
