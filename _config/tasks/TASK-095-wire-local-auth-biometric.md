# TASK-095: Wire OS biometric gate (PIN remains AEAD root)

**ID:** TASK-095  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** In progress  
**Priority:** Medium  
**Audit findings:** M-10  
**MASVS:** MASVS-AUTH-2  
**Owner area:** mobile  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Wire `local_auth` (or native MethodChannel) so optional biometric UX invokes a real OS prompt, without replacing PIN as the cryptographic root for AEAD.

## Problem summary

`HostBiometricGate` returns unavailable when injector is null; `local_auth` is not in `pubspec.yaml`. Biometric never binds Keychain/Keystore access today.

## Acceptance Criteria

- [ ] On-device biometric prompt appears when enabled
- [ ] Cancel / failure falls back to PIN
- [ ] No biometric success path without OS auth
- [ ] PIN remains required for AEAD seal/unseal (document invariant)
- [ ] Optional: biometric-bound Keystore wrap **in addition to** PIN AEAD if product requires (document choice)
- [ ] Evidence updates FEAT-060 / beta evidence pack
- [ ] CHANGELOG / FEAT-087 when Done

## Scope

**In:** biometric gate wiring + dependency  
**Out:** removing PIN; server attestation

## Dependencies

- Extends FEAT/TASK-060 soft gap; related TASK-099 integrity

## Files and Crates

- `mobile/lib/security/biometric_gate.dart`, `unlock_controller.dart`
- `mobile/pubspec.yaml`
- `_config/beta/feat-060-biometric-integrity-evidence.md`

## Implementation Notes

Keep comments/docs: biometric never replaces PIN for AEAD.

## Test Plan

- Device lab: prompt, cancel → PIN, success path
- CI fixtures remain for hosts without biometrics

## Documentation Updates

- FEAT-060 evidence; FEAT-087; CHANGELOG

## Definition of Done

- [ ] Code
- [ ] Tests + device evidence
- [ ] Feature/task docs complete
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] Architecture/documentation scripts pass
