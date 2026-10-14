# TASK-095: Wire OS biometric gate (PIN remains AEAD root)

**ID:** TASK-095  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** Done  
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

- [x] On-device biometric prompt appears when enabled (`local_auth` + FragmentActivity / Face ID usage string)
- [x] Cancel / failure falls back to PIN
- [x] No biometric success path without OS auth (fake driver / empty enrollment tests)
- [x] PIN remains required for AEAD seal/unseal (documented invariant)
- [x] Optional biometric-bound Keystore wrap **deferred** (document choice — PIN-only AEAD)
- [x] Evidence updates FEAT-060 / beta evidence pack
- [x] CHANGELOG / FEAT-087 when Done

## Soft gaps

| Gap | Path |
|-----|------|
| Device-lab OS prompt visual | Human enroll on Android/iOS — verify-notes |

## Scope

**In:** biometric gate wiring + dependency  
**Out:** removing PIN; server attestation; biometric Keystore wrap

## Dependencies

- Extends FEAT/TASK-060 soft gap; related TASK-099 integrity

## Files and Crates

- `mobile/lib/security/biometric_gate.dart`
- `MainActivity.kt` → `FlutterFragmentActivity`
- `mobile/pubspec.yaml` (`local_auth`)
- `_config/beta/feat-060-biometric-integrity-evidence.md`

## Implementation Notes

1. `PluginLocalAuthDriver` uses `biometricOnly: true` so device credential is not a substitute for app PIN AEAD.
2. Unlock UI still requires PIN after biometric OK.

## Test Plan

- [x] Unit: fake driver success / fail / no enroll / throw
- [x] Widget: PIN fallback + biometric-then-PIN
- [ ] Device lab: OS prompt (human)

## Documentation Updates

- FEAT-060 evidence; FEAT-087; CHANGELOG

## Definition of Done

- [x] Code
- [x] Tests + device evidence notes (lab residual)
- [x] Feature/task docs complete
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] Architecture/documentation scripts pass
