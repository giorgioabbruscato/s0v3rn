# TASK-078: Capability-based auth middleware for REST

**ID:** TASK-078  
**Feature:** FEAT-078  
**Sprint:** security-audit-2026-10-14 P0  
**Priority:** Critical  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Implement ADR §4.3 Ed25519 capability authentication as Axum middleware/extractors so `/api/v1/*` and `/federation/v1/*` mutating and sensitive reads reject unsigned or invalid requests — closing the systemic Critical API2 gap and enabling object-level checks on swarm rotate and related writes (security audit **SC-HIGH-001** swarm/federation/gRPC surface; pairs with TASK-080–081 for **SC-CRIT-001–002**).

## Acceptance Criteria

- [x] Signed envelope (identity pubkey + signature over method|path|body hash|timestamp|nonce) verified before handler body runs on sensitive routes
- [x] Missing/invalid/skewed/replayed signature → `401`; wrong identity for bound resource → `401`/`403`
- [x] `POST /api/v1/swarm/rotate` requires sovereign-identity (or operator admin) capability — covers audit **[High] API1/API5: Swarm rotate rewrites any sovereign_id assignment**
- [x] Fail closed when auth config incomplete for non-dev profiles
- [x] Integration tests: no signature → `401`; valid Ed25519 → success; foreign identity → `401`
- [x] Audit refs closed or superseded: **[Critical] API2: Capability-based authentication not enforced on REST**; swarm-rotate High finding; security-audit **SC-HIGH-001**; Hunt authz companion to H1
- [x] FEAT/TASK docs + CHANGELOG cite FEAT-078 / TASK-078

## Scope

**In**

- `server/src/api/` auth layer; router wiring in `mod.rs`
- Canonical signing bytes; nonce/replay store or short TTL window
- Swarm rotate authorization (extends Done TASK-040)

**Out**

- Recovery guardian token design (TASK-079)
- Message/prekey object proofs beyond shared middleware (TASK-080/081)
- gRPC mTLS (TASK-083)
- Client UI for signing (may land in follow-up; server must enforce)

## Files and Crates

`server/src/api/mod.rs`, `server/src/api/capability_auth.rs`, `server/src/nonce_cache.rs`, `server/src/api/swarm.rs`, `server/src/config.rs`, `crates/sovereign-crypto` (verify), integration tests under `server/`

## Implementation Notes

1. Source: `stages/03_verify/output/api-audit-report.md` — Critical API2 systemic; High swarm rotate. Also `stages/03_verify/output/security-audit-2026-10-14/` P0 #1/#5 (**SC-HIGH-001**).
2. Headers: `X-Sovereign-Capability-Id`, `X-Sovereign-Timestamp`, `X-Sovereign-Nonce`, `X-Sovereign-Signature`.
3. Canonical: `METHOD|path|body_sha256_hex|timestamp|nonce`.
4. Lab may set `capability_auth.require=false` for unsigned smoke; non-lab refuses start unless `require=true`.
5. Object-level BOLA for messages/prekeys remains TASK-080/081 on top of this gate.

## Test Plan

- Unit: canonical message bytes, skew, nonce replay
- Integration: ADR-style requests without/with/wrong signature
- TDD: write reject tests first against current open router

## Documentation Updates

- FEAT-078; amend Phase-4 / FEAT-038–043 notes that auth is required
- CHANGELOG Unreleased
- OpenAPI once TASK-086 lands

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
