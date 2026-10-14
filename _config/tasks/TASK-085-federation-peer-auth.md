# TASK-085: Federation peer authentication and trust

**ID:** TASK-085  
**Feature:** FEAT-078  
**Sprint:** security-audit-2026-10-14 P0  
**Priority:** High  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Authenticate federation handshake and lookup/relay trust: allow-list peers, stop honor-system admits and home-server squatting, require integrity on outbound peer JSON, and disable unsafe redirect following — closing Medium API2/API5/API6/API10 findings and security-audit **SC-HIGH-001** federation mutations (executive P0 #5).

## Acceptance Criteria

- [x] `POST /federation/v1/handshake`: only allow-listed `federation.peers` with mTLS or signed challenge; random peer → `403`; no blind `put_node_status(..., 1.0, true)`
- [x] `GET /federation/v1/user/lookup`: unknown `sovereign_id` → `404` (no default claim of local `home_server`); registered ids return signed home claim when applicable
- [x] Outbound `FederationClient` validates signed lookup/handshake/relay responses and/or mTLS peer identity; tampered unsigned body rejected
- [x] HTTP client `redirect::Policy::none()` (or block private/link-local on redirect); HTTPS-only peers preferred
- [x] Audit refs: **[Medium] API5/API2: Federation handshake admits peers on honor system**; **[Medium] API6: Federation lookup claims home for unknown sovereign_ids**; **[Medium] API10: Federation client trusts peer JSON without integrity**; **[Potential Low] API7: Federation HTTP client follows redirects**; security-audit **SC-HIGH-001**; Hunt H3
- [x] Extends Done TASK-043 / TASK-050; coordinate with TASK-083 identity; CHANGELOG

## Scope

**In**

- `server/src/api/federation.rs`, `server/src/federation_client.rs`, `server/src/federation_auth.rs`
- Peer allow-list / DPA attestation storage notes

**Out**

- Full multi-node mesh product UX
- REST capability middleware (TASK-078) — compose where federation routes share the router

## Files and Crates

`server/src/api/federation.rs`, `server/src/federation_client.rs`, config peer list, tests

## Implementation Notes

1. DPA acceptance remains necessary but not sufficient — Ed25519 signed challenge + `peer_keys` allow-list.
2. SSRF residual is operator-peer driven; redirects disabled (`Policy::none()`).
3. Reputation writes via handshake only after verified enrollment (server sets 1.0).
4. Lab Compose: `server/config/federation-lab-node-{a,b}.toml` with public fixture seeds.

## Test Plan

- Random peer handshake → `403`
- Unknown lookup → `404`
- Tampered peer JSON → client error
- Peer 302 to link-local → client error (no redirect follow)

## Documentation Updates

- FEAT-043 / FEAT-050 / FEAT-078; CHANGELOG

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
