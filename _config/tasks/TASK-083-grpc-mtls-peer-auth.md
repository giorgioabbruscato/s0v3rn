# TASK-083: gRPC mTLS and authenticated node status

**ID:** TASK-083  
**Feature:** FEAT-078  
**Sprint:** security-audit-2026-10-14 P0  
**Priority:** High  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Complete the FEAT-048 / architecture mTLS follow-up: require client certificates for `NodeService` when TLS is required, bind `ReportNodeStatus` to the authenticated peer identity, and keep cleartext gRPC off public interfaces — closing High API2/API5 gRPC findings and security-audit **SC-HIGH-001** / **SC-HIGH-004** (gRPC portion).

## Acceptance Criteria

- [x] When `grpc_tls.require=true`, tonic mutual TLS with pinned client CA; connections without valid client cert fail
- [x] Cleartext / non-mTLS bind restricted to loopback via config validation (non-lab)
- [x] `ReportNodeStatus`: only accept status when mTLS peer identity matches `node_id` (e.g. cert SAN); clamp reputation server-side; spoofed node_id → rejected
- [x] Other RPCs (`RouteMessage`, `SyncSwarmState`, `RequestPreKey`) inherit connection-level auth
- [x] Opaque gRPC internal errors (no `e.to_string()` to clients) — covers **[Low] API8: gRPC internal errors may echo DB error strings**
- [x] Audit refs: **[High] API2: gRPC NodeService accepts unauthenticated clients (no mTLS)**; **[High] API5: Unauthenticated node reputation / availability writes**; security-audit **SC-HIGH-001**, **SC-HIGH-004**; Hunt H6
- [x] Extends Done TASK-042 / TASK-048 (TLS server identity shipped; mTLS was phased follow-up in FEAT-048); CHANGELOG

## Scope

**In**

- `server/src/grpc.rs`, TLS config in `server/src/config.rs` / `default.toml`
- Client CA / peer enrollment docs

**Out**

- REST capability auth (TASK-078)
- Federation REST peer crypto (TASK-085) — coordinate identity model

## Files and Crates

`server/src/grpc.rs`, `server/proto/node.proto` (if metadata needed), `server/config/*`, `_config/deployment.md`

## Implementation Notes

1. FEAT-048 explicitly deferred mTLS — this task is that follow-up.
2. Federation handshake reputation writes on REST are TASK-085.
3. Verification: no client cert → fail; untrusted cert → fail; enrolled cert → RPC OK.
4. Peer identity = X.509 SAN DNS names + CN; `ReportNodeStatus.node_id` must match one.
5. Lab may keep cleartext/non-mTLS on non-loopback (`SOVEREIGN_LAB`); non-lab refuses.

## Test Plan

- Integration/smoke with test CA and client certs (`grpc::tls_tests`)
- Spoofed `ReportNodeStatus` for another node_id → rejected
- Forced DB error → generic status; detail only in server logs (`opaque_internal`)

## Documentation Updates

- FEAT-048 / FEAT-078; `_config/deployment.md`; CHANGELOG

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
