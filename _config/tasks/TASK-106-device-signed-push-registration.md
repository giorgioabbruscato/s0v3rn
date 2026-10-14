# TASK-106: Device-signed push registration

**ID:** TASK-106  
**Feature:** FEAT-079  
**Sprint:** security-audit-2026-10-14 P1  
**Priority:** High  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Require device/identity-bound signatures on push token registration and apply IP/identity rate buckets so unauthenticated callers cannot flood or hijack the wake-only push directory (SC-HIGH-002 / Hunt H8).

## Acceptance Criteria

- [ ] `POST /api/v1/devices/push` (or live path) rejects missing/invalid device or identity signature → `401`
- [ ] Registration binds `device_id` / push token to verified pubkey; foreign identity cannot overwrite another device’s token
- [ ] Per-IP and per-identity rate limits on register (compose with TASK-082 buckets)
- [ ] Unregister path exists or is covered by TASK-105 erase fan-out
- [ ] Wake-only payload rules (ADR-003) unchanged — no message content in push
- [ ] Audit refs: **SC-HIGH-002**; Hunt H8; OWASP A01; rate companion TASK-082
- [ ] FEAT/TASK docs + CHANGELOG cite FEAT-079 / TASK-106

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

1. Source: `security-audit-2026-10-14/00-executive-summary.md` P1 #6; `01-owasp-audit.md` unauthenticated push; Hunt H8.
2. Align signing envelope with TASK-078 where practical.
3. Keep fixture tokens in tests opaque (Accepted Risk in secrets audit).

## Test Plan

- Unsigned register → `401`; signed → success
- Identity A cannot replace B’s `device_id` token
- Flood register → `429`

## Documentation Updates

- FEAT-079; ADR-003 cross-link; FEAT-072 if applicable; CHANGELOG

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
