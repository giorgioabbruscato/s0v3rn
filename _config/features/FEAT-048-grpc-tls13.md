# FEAT-048: gRPC TLS 1.3 termination

**ID:** FEAT-048  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Sprint 6 exposed gRPC on `:8444` with a soft gap: terminate TLS 1.3 in front of gRPC for production. Architecture requires TLS 1.3 for node communication. Closing this gap is required for production networking and M6.

## Behavior

Happy path: document and ship TLS 1.3 termination for gRPC `:8444` via sidecar (e.g. reverse proxy) **or** tonic-native TLS; update `_config/deployment.md` so the TLS 1.3 checklist item can be closed; smoke test proves a TLS client handshake to the gRPC endpoint succeeds and plaintext-only exposure is not the production default.

Edge cases:

- Missing certs in prod → refuse to advertise secure gRPC / fail start per documented mode.
- Dev localhost may use self-signed or optional TLS with explicit config—never recommend disabling TLS in prod.
- mTLS for node↔node: **Done** via TASK-083 (`client_ca_path` / `SOVEREIGN_GRPC_TLS_CLIENT_CA`; `require=true` mandates mTLS).

## Architecture

`server/` gRPC (tonic) module from FEAT-042. Deployment may use Docker sidecar or in-process TLS. No change to E2EE message crypto. Aligns with `_config/architecture-decisions.md` TLS 1.3 for external communication.

## Public APIs / UI Surfaces

- gRPC `:8444` with TLS 1.3 in production topology
- Config knobs for cert/key paths or sidecar compose service
- Smoke test command/script documented

## Security and Privacy

- TLS 1.3 only for production external gRPC.
- No PII in TLS/access logs; do not log cert private keys.
- Prefer modern cipher suites defaulted by the terminator/stack.

## Configuration, Limits, and TTLs

- Cert paths / ACME / compose overlays documented in `_config/deployment.md`
- Certificate rotation notes (link existing rotate guidance)

## Testing

- Smoke: TLS handshake to gRPC port succeeds
- Optional: automated test with test certs in CI
- Deployment checklist TLS item closable with evidence

## Related Documents

- ADRs: `_config/architecture-decisions.md` (TLS 1.3)
- Phase / sprint: `_config/sprints/13_SPRINT_7_TASKS.md` Task 7.5
- Tasks: TASK-048
- Related: FEAT-042, `_config/deployment.md` Security Checklist
- Changelog: Unreleased item referencing FEAT-048 (on implementation)

## How to Operate / Debug

1. Deploy with TLS overlay; verify `deployment.md` TLS checklist.
2. On handshake failure, check cert chain, SNI, and port publish.
3. Do not fall back to cleartext gRPC on public interfaces.
