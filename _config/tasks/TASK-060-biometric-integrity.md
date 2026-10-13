# TASK-060: Sprint 9 Task 9.4 — Biometric + integrity gates

**ID:** TASK-060  
**Feature:** FEAT-060  
**Sprint:** Sprint 9  
**Status:** Done  

## Goal

Biometric unlock path, jailbreak/root gates with clear UX, PIN/secure-element fallback, beta evidence.

## Acceptance Criteria

- [x] Biometric unlock on supported iOS/Android (host plugin soft gap documented; CI fixtures)
- [x] Jailbreak/root detection gates with clear UX on fail
- [x] PIN / secure-element fallback per Phase 5 key hierarchy
- [x] Evidence recorded for beta cohort ops
- [x] FEAT/TASK-060 Done; CHANGELOG cites FEAT-060

## Scope

**In:** mobile unlock + integrity UX  
**Out:** store submission; server attestation

## Files and Crates

`mobile/lib/security/`, `mobile/test/unlock_security_test.dart`, `scripts/biometric_integrity_smoke.sh`, `_config/beta/feat-060-biometric-integrity-evidence.md`

## Test Plan

- `./scripts/biometric_integrity_smoke.sh`

## Documentation Updates

- Roadmap 9.4 Done; CHANGELOG FEAT-060

## Implementation Notes

Fixture gates for CI; host MethodChannels for device lab.

## Definition of Done

- [x] Code + tests + docs + gates + CHANGELOG
