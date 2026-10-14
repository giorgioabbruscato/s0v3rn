# TASK-106: Device-signed push registration

**ID:** TASK-106  
**Feature:** FEAT-079  
**Sprint:** security-audit-2026-10-14 P1  
**Priority:** High  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Require device/identity-bound signatures on push token registration and apply IP/identity rate buckets so unauthenticated callers cannot flood or hijack the wake-only push directory (SC-HIGH-002 / Hunt H8).

## Acceptance Criteria

- [x] `POST /api/v1/devices/push` (or live path) rejects missing/invalid device or identity signature → `401`
- [x] Registration binds `device_id` / push token to verified pubkey; foreign identity cannot overwrite another device’s token
- [x] Per-IP and per-identity rate limits on register (compose with TASK-082 buckets)
- [x] Unregister path exists or is covered by TASK-105 erase fan-out (`DELETE /api/v1/devices/push` + DSAR)
- [x] Wake-only payload rules (ADR-003) unchanged — no message content in push
- [x] Audit refs: **SC-HIGH-002**; Hunt H8; OWASP A01; rate companion TASK-082
- [x] FEAT/TASK docs + CHANGELOG cite FEAT-079 / TASK-106

## Scope

**In**

- `server/src/api/push.rs`, `server/src/push.rs`
- Signature verify helpers (crypto crate / shared with TASK-078 patterns)

**Out**

- Live FCM/APNs provider integration (soft gap)
- Prekey PoP (TASK-081)
- Client UI beyond signing the register request

## Files and Crates

`server/src/api/push.rs`, `server/src/push.rs`, `crates/sovereign-crypto`, `server` tests

## Implementation Notes

1. Canonical: `PUSH-REG|{owner}|{device_id}|{sha256(token)}|{provider}|{ts}|{nonce}` signed by owner Ed25519.
2. Dual rate buckets: `push` (device) + `push_id` (owner public id).
3. `DELETE` unregister with `PUSH-UNREG|…`; DSAR erase still fans out via `unregister_owner`.

## Test Plan

- Unsigned register → `401`; signed → success
- Identity A cannot replace B’s `device_id` token
- Flood register → `429`

## Documentation Updates

- FEAT-079; ADR-003 cross-link; FEAT-072 if applicable; CHANGELOG

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
