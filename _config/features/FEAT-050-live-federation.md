# FEAT-050: Live multi-node federation

**ID:** FEAT-050  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

FEAT-043 implemented federation handshake, relay, and lookup against in-process/test doubles, with a soft gap for live multi-node TLS mesh. M6 needs proof that ≥2 live `sovereign-node` instances federate (handshake/relay/lookup) under a compose topology, TLS-aware, with no PII logs.

## Behavior

Happy path: compose (or equivalent) runs ≥2 `sovereign-node` instances; federation handshake succeeds with DPA; relay and home-server lookup work across nodes; tests or documented smoke script exercise the path; TLS-aware (works with FEAT-048 production path or documented test TLS).

Edge cases:

- Peer down → timeout/retry per existing policy; clear errors.
- TLS mismatch → fail safely; no cleartext fallback on public compose profiles.
- Lookup miss → HTTP `404` without claiming local home (TASK-085); no PII leak.

## Architecture

Extends `server/src/api/federation.rs` (FEAT-043) with outbound `FederationClient` (`server/src/federation_client.rs`) for peer fan-out lookup. Compose multi-node topology (`docker-compose.federation.yml`); HTTPS peer URLs via reqwest/rustls; gRPC TLS via FEAT-048. No PII in federation logs (debug: URL + byte lengths only).

## Public APIs / UI Surfaces

- Existing federation REST surfaces exercised live (`/federation/v1/handshake|message/relay|user/lookup`)
- Env: `SOVEREIGN_FEDERATION_PEERS` (comma-separated `http(s)://` bases), `SOVEREIGN_FEDERATION_ENABLED`
- Smoke: `scripts/federation_live_smoke.sh`; automated: `cargo test -p server --test federation_live`

## Security and Privacy

- TLS-aware federation (`https://` peers); no PII in logs.
- TASK-085: enrolled `peer_keys` + Ed25519 signed handshake/lookup/relay; outbound client verifies signatures; redirects disabled.
- Encrypted blobs only at rest (FEAT-047).
- Do not log recovery material or message plaintext.

## Configuration, Limits, and TTLs

- Peer list / seed nodes via TOML `[federation].peers` or `SOVEREIGN_FEDERATION_PEERS`
- Enrollment: `[federation.peer_keys]`, `[federation.peer_node_ids]`, `signing_key_hex` / `SOVEREIGN_FEDERATION_SIGNING_KEY_HEX`
- Lab Compose configs: `server/config/federation-lab-node-*.toml`
- Existing TTLs and rate limits unchanged

## Testing

- Integration: `server/tests/federation_live.rs` — ≥2 live loopback Axum stacks handshake, relay, lookup
- Compose optional: `docker-compose.federation.yml` + curl path in smoke script
- HTTPS URL shape accepted; connect failures map to `Unreachable`/`Timeout` (no panic)

## Related Documents

- ADRs: `_config/architecture-decisions.md` (TLS / federation)
- Phase / sprint: `_config/sprints/13_SPRINT_7_TASKS.md` Task 7.7
- Tasks: TASK-050
- Related: FEAT-043, FEAT-042, FEAT-048
- Changelog: Unreleased item referencing FEAT-050
- Evidence: `stages/03_verify/output/verify-notes-feat-050.md`

## How to Operate / Debug

1. Preferred automated proof: `./scripts/federation_live_smoke.sh` (or `cargo test -p server --test federation_live`).
2. Optional compose: `docker compose -f docker-compose.federation.yml up --build -d` then re-run smoke (ports 18443/28443).
3. On failure, check peer URLs, TLS certs, and DPA handshake logs (redact secrets). Prefer `https://` peers in production; FEAT-048 for gRPC TLS.
