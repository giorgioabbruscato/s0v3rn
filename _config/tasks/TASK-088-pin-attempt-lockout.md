# TASK-088: PIN attempt rate-limit and lockout

**ID:** TASK-088  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** In progress  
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

- [ ] Progressive delay after consecutive wrong PINs; documented max attempts / cooldown
- [ ] Optional secure wipe after N failures is product-gated (spec link); if deferred, explicit residual noted
- [ ] Telemetry / logs never include PIN or PIN-derived material
- [ ] Tests cover lockout transitions and successful unlock reset
- [ ] CHANGELOG / FEAT-087 updated when Done

## Scope

**In:** unlock controller + UI lockout UX  
**Out:** changing Argon2id params (TASK-100); full Auto-Wipe product unless scoped in

## Dependencies

- Complements TASK-087 (real AEAD makes lockout meaningful)
- Related: TASK-100 (KDF params)

## Files and Crates

- `mobile/lib/security/unlock_screen.dart`, `unlock_controller.dart`
- `_config/crypto-security.md` residual risks

## Implementation Notes

1. Persist attempt state securely enough to survive process kill (not plaintext PIN).
2. Consider device-bound wrapping of sealed blobs as follow-on.

## Test Plan

- Unit: N failures → blocked for T; success resets counter
- Manual: wrong PIN spam on device shows backoff

## Documentation Updates

- FEAT-087; crypto-security residual closure note; CHANGELOG

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
