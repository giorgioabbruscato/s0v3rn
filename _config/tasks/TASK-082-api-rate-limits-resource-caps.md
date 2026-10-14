# TASK-082: Global API rate limits and message resource caps

**ID:** TASK-082  
**Feature:** FEAT-078  
**Sprint:** security-audit-2026-10-14 P0  
**Priority:** High  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Enforce server-side abuse controls on REST message store and gRPC `RouteMessage`: verified PoW, IP/token-bucket rate limits, ciphertext size/TTL caps, and structured access audit logs (no bodies/tokens) — closing security-audit **SC-HIGH-005** / **SC-MED-009** and High/Medium/Low API4 findings.

## Acceptance Criteria

- [x] Token-bucket (or equivalent) via tower middleware: per-IP and/or per-capability on `POST /api/v1/messages`, `POST /federation/v1/message/relay`, `POST /api/v1/recovery/vault`, `POST /api/v1/devices/push` — exceed → `429`
- [x] Server verifies attached PoW on message store (and gRPC `RouteMessage` when applicable); missing/invalid PoW → `400`/`429` (FEAT-009/010 client PoW alone is insufficient)
- [x] Tighter limits on recovery and federation than general message store
- [x] `ttl_secs` clamped to documented `[min, max]`; ciphertext byte cap (align onion 4KiB or Phase-4 max); explicit `DefaultBodyLimit` → oversize `400`/`413`
- [x] Prekey `rate_allow` also keys by authenticated capability fingerprint and/or source IP (not only `up:{sovereign_id}` / `dl:{sovereign_id}`)
- [x] Push `HashMap` max entries + TTL or persist; beyond cap → `429`/`507`
- [x] Structured access audit logs for authz failures, rate limits, and sensitive route hits — fields: timestamp, route, outcome, peer hash/IP class; **never** bodies, tokens, ciphertext, DB keys (Hunt G-01)
- [x] Optional: rate-limit unauthenticated `GET /api/v1/swarm/{sovereign_id}` (audit **[Low] API3** enumeration)
- [x] Audit refs: **[High] API4: Missing rate limits on messages, federation, recovery, push**; **[High] API4: Unbounded message TTL and ciphertext size on store**; **[Medium] API4: Prekey rate limit keyed by sovereign_id**; **[Low] API4: Push registration directory unbounded in memory**; security-audit **SC-HIGH-005**, **SC-MED-009**; Hunt G-01/G-02 / H1/H7
- [x] Related: TASK-010 (client stranger limits), TASK-039 (prekey 100/min); CHANGELOG

## Scope

**In**

- `server/src/api/messages.rs`, `federation.rs`, `recovery.rs`, `push.rs`, `prekeys.rs`, `grpc.rs` (`RouteMessage`)
- `server/src/db.rs` store_message validation; `server/src/push.rs`
- `server/src/api/mod.rs` middleware layers; tracing/access-log layer
- PoW verify using existing sovereign-crypto / FEAT-009 engine

**Out**

- Auth proofs (TASK-078+)
- Full SIEM / Sigma rule packaging (P2 hunt graduate)

## Files and Crates

`server/src/abuse.rs`, `server/src/access_log.rs`, `server/src/api/*`, `server/src/grpc.rs`, `server/src/push.rs`, `server/src/config.rs` (`[abuse]`), `crates/sovereign-crypto` (PoW)

## Implementation Notes

1. Fixed-window `Db::rate_allow` buckets keyed by SHA-256 peer/capability fingerprint (`msg:`, `fed:`, `recovery:`, `push:`, `prekey_*`, `swarm_get`, `grpc_route`).
2. Message store PoW: challenge = SHA-256(`message_id|swarm_id|ciphertext_hex`); fields `pow_nonce` + `pow_difficulty`.
3. gRPC RouteMessage: size cap + rate limit (onion path has no separate PoW fields in proto).
4. Access logs: `target=sovereign_node::access` with route/outcome/peer fingerprint only.

## Test Plan

- Exceed RPS → `429`; under limit OK
- Store without PoW → `400`/`429`; with valid PoW → success (auth permitting)
- Oversize TTL/body → `400`/`413`
- Push beyond cap → `429`/`507`
- Access log line present on reject; redaction test ensures no token/body fields

## Documentation Updates

- FEAT-078 / FEAT-036 config; CHANGELOG; `server/config/default.toml` `[abuse]`

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
