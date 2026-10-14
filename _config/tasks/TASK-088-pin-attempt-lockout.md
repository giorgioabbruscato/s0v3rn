# TASK-088: PIN attempt rate-limit and lockout

**ID:** TASK-088  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** Done  
**Priority:** High  
**Audit findings:** M-03  
**MASVS:** MASVS-AUTH-1, MASVS-STORAGE-2  
**Owner area:** mobile  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Add progressive delay and maximum attempt handling on PIN unlock so offline attackers with a stolen sealed blob cannot brute short PINs at interactive speed limited only by Argon2id cost.

## Problem summary

Unlock UI submits PIN with no attempt counter, backoff, or wipe policy (`unlock_screen.dart` / `unlock_controller.dart`), contradicting residual “rate-limit at UI” in crypto-security docs.

## Acceptance Criteria

- [x] Progressive delay after consecutive wrong PINs; documented max attempts / cooldown
- [x] Optional secure wipe after N failures is product-gated (spec link); if deferred, explicit residual noted
- [x] Telemetry / logs never include PIN or PIN-derived material
- [x] Tests cover lockout transitions and successful unlock reset
- [x] CHANGELOG / FEAT-087 updated when Done

## Policy (documented)

| Parameter | Value |
|-----------|--------|
| Progressive delays (after failure N) | 1s, 2s, 4s, 8s, 16s, 32s, 60s, 120s, 300s |
| Max failures before long cooldown | 10 |
| Cooldown after max failures | 15 minutes |
| Persist | `SecurePinAttemptStore` — attempt count + unlock-available epoch only |

## Residual

- **Auto-Wipe after N failures** not shipped — product-gated under Phase 5 §5.5 ⬜ ([TASK-103](TASK-103-phase5-checklist-alignment.md) aligned); progressive lockout remains. UI notes the residual when lockout is active.

## Scope

**In:** unlock controller + UI lockout UX + persisted attempt store  
**Out:** changing Argon2id params (TASK-100); full Auto-Wipe product

## Dependencies

- Complements TASK-087 (real AEAD makes lockout meaningful)
- Related: TASK-100 (KDF params)

## Files and Crates

- `mobile/lib/security/pin_lockout.dart`, `secure_pin_attempt_store.dart`
- `mobile/lib/security/unlock_controller.dart`, `unlock_screen.dart`
- `mobile/test/pin_lockout_test.dart`
- `_config/crypto-security.md` residual note

## Implementation Notes

1. Persist attempt state in Keychain/Keystore (`SecurePinAttemptStore`) so it survives process kill — never plaintext PIN.
2. `UnlockController.unsealWithPin` enforces lockout before FFI; AEAD_FAILED increments; success clears.
3. Device-bound wrapping of sealed blobs remains a follow-on.

## Test Plan

- [x] Unit: N failures → blocked for T; success resets counter; 10 → 15m cooldown; messages exclude PIN
- [ ] Manual: wrong PIN spam on device shows backoff (device lab residual)

## Documentation Updates

- FEAT-087; crypto-security residual closure note; CHANGELOG

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
