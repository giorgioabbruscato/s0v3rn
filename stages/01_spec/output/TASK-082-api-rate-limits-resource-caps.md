# TASK-082: Global API rate limits and message resource caps

**ID:** TASK-082  
**Feature:** FEAT-078  
**Sprint:** security-audit-2026-10-14 P0  
**Priority:** High  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Enforce server-side abuse controls on REST message store and gRPC `RouteMessage`: verified PoW, IP/token-bucket rate limits, ciphertext size/TTL caps, and structured access audit logs (no bodies/tokens) — closing security-audit **SC-HIGH-005** / **SC-MED-009** and High/Medium/Low API4 findings.

## Acceptance Criteria

- [ ] Token-bucket (or equivalent) via tower middleware: per-IP and/or per-capability on `POST /api/v1/messages`, `POST /federation/v1/message/relay`, `POST /api/v1/recovery/vault`, `POST /api/v1/devices/push` — exceed → `429`
- [ ] Server verifies attached PoW on message store (and gRPC `RouteMessage` when applicable); missing/invalid PoW → `400`/`429` (FEAT-009/010 client PoW alone is insufficient)
- [ ] Tighter limits on recovery and federation than general message store
- [ ] `ttl_secs` clamped to documented `[min, max]`; ciphertext byte cap (align onion 4KiB or Phase-4 max); explicit `DefaultBodyLimit` → oversize `400`/`413`
- [ ] Prekey `rate_allow` also keys by authenticated capability fingerprint and/or source IP (not only `up:{sovereign_id}` / `dl:{sovereign_id}`)
- [ ] Push `HashMap` max entries + TTL or persist; beyond cap → `429`/`507`
- [ ] Structured access audit logs for authz failures, rate limits, and sensitive route hits — fields: timestamp, route, outcome, peer hash/IP class; **never** bodies, tokens, ciphertext, DB keys (Hunt G-01)
- [ ] Optional: rate-limit unauthenticated `GET /api/v1/swarm/{sovereign_id}` (audit **[Low] API3** enumeration)
- [ ] Audit refs: **[High] API4: Missing rate limits on messages, federation, recovery, push**; **[High] API4: Unbounded message TTL and ciphertext size on store**; **[Medium] API4: Prekey rate limit keyed by sovereign_id**; **[Low] API4: Push registration directory unbounded in memory**; security-audit **SC-HIGH-005**, **SC-MED-009**; Hunt G-01/G-02 / H1/H7
- [ ] Related: TASK-010 (client stranger limits), TASK-039 (prekey 100/min); CHANGELOG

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

`server/src/api/*`, `server/src/grpc.rs`, `server/src/db.rs`, `server/src/push.rs`, `crates/sovereign-crypto` (PoW), config knobs in `server/src/config.rs`

## Implementation Notes

1. Contrast existing `prekeys.rs` `rate()` helper — generalize.
2. Reject when DB size watermark exceeded if feasible.
3. Document trade-off if per-id limits remain as secondary buckets.
4. Source also: `security-audit-2026-10-14/` executive P0 #4.

## Test Plan

- Exceed RPS → `429`; under limit OK
- Store without PoW → `400`/`429`; with valid PoW → success (auth permitting)
- Oversize TTL/body → `400`/`413`
- Push beyond cap → `429`/`507`
- Access log line present on reject; redaction test ensures no token/body fields

## Documentation Updates

- FEAT-078 / FEAT-036 config; CHANGELOG

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
