# FEAT-078: API security hardening (OWASP API Top 10 audit)

**ID:** FEAT-078  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

The 2026-10-14 OWASP API Security Top 10 audit (`stages/03_verify/output/api-audit-report.md`) found Critical gaps in authorization and authentication relative to ADR §4.3 and Phase-4 API specs. Self-hosted nodes that expose REST/gRPC without capability proofs, guardian verification, rate limits, or mTLS risk ciphertext/metadata abuse, key-directory poisoning, recovery-fragment theft, and federation trust corruption. Operators and users need the dumb-node store to match the project’s stated security model before public bind / federation.

## Behavior

Happy path: clients prove identity via Ed25519 capability signatures (or equivalent) on sensitive REST operations; recovery vaults require a real guardian secret on retrieve; prekey uploads are identity-signed; gRPC peers use mTLS; federation peers are allow-listed and authenticated; defaults bind loopback and refuse insecure prod profiles; OpenAPI matches deployed routes.

Edge cases: missing/invalid signature → `401`; wrong guardian token → `401`; unknown federation peer → `403`/`404`; oversize TTL/body → `400`/`413`; rate exceed → `429`; incomplete TLS/auth config on public bind → process refuses to start.

## Architecture

Primarily `server/` (Axum REST, Tonic gRPC, SQLCipher DB, federation client). Capability verify may use `crates/sovereign-crypto` Ed25519. Aligns with `_config/architecture-decisions.md` §4.3 Authorization and Phase-4 server API. No plaintext message content on the server; auth closes metadata/availability/key-directory gaps.

## Public APIs / UI Surfaces

- All mutating/sensitive REST under `/api/v1/*` and `/federation/v1/*` (auth envelope)
- Recovery vault create/retrieve with stored guardian verifier
- Prekey upload with `signature`; message delete with `deletion_signature`
- gRPC `NodeService` with mutual TLS
- Config/defaults for bind, DB key, TLS require
- OpenAPI inventory of live routes

## Security and Privacy

- Never log guardian tokens, DB keys, ciphertext, or private keys
- Capability nonces/timestamps resist replay; constant-time guardian compare
- Fail closed when auth/TLS config incomplete for non-loopback binds

## Configuration, Limits, and TTLs

- Message TTL bounds (e.g. Phase-4 table); ciphertext size cap; body limit layer
- Per-IP / per-capability rate limits; tighter buckets for recovery/federation
- Recovery vault 24h TTL retained; single-take retained
- gRPC TLS require + client CA in production profile

## Testing

Integration tests: unauthenticated → reject; valid capability → success; cross-identity → reject. See child TASK test plans. Coverage for new auth/rate paths must meet harness thresholds.

## Related Documents

- ADRs: `_config/architecture-decisions.md` §4.3 Authorization; FEAT-048 (TLS; mTLS follow-up)
- Audit: `stages/03_verify/output/api-audit-report.md`
- Four-domain package: `stages/03_verify/output/security-audit-2026-10-14/` (**SC-CRIT-001–003**, **SC-HIGH-001/004/005**, **SC-MED-009**) — P0 authz/TLS/flood map to TASK-078…085; privacy/secrets/CI → FEAT-079
- Phase: `_config/phases/04_PHASE_4_SERVER_DATABASE.md`
- Tasks: TASK-078 … TASK-086
- Companion: FEAT-079 (DSAR, DB-key refuse, push sign, deps, CI)
- Index: `_config/sprints/15_SECURITY_AUDIT_TASKS.md`
- Prior Done surfaces: TASK-036/038/039/040/041/042/043/048
- P0 Done: TASK-078…085 (capability middleware; recovery guardian; message BOLA; prekey PoP; abuse/PoW/rates; gRPC mTLS; secure defaults; federation peer auth)
- Inventory Done: TASK-086 (`server/openapi.yaml` + `scripts/check_openapi_routes.py` + `_config/api-inventory.md`)
- Changelog: Unreleased item referencing FEAT-078 / TASK-078…086

## How to Operate / Debug

Operators enable auth/TLS via TOML/env; failed starts log which required flag is missing. Auth failures return opaque `401`/`403` with request id in server logs only. Re-run API audit checklist after promote.
