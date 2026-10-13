# TASK-060: Sprint 9 Task 9.4 — Biometric + integrity gates

**ID:** TASK-060  
**Feature:** FEAT-060  
**Sprint:** Sprint 9  
**Status:** Proposed  

## Goal

Biometric unlock path, jailbreak/root gates with clear UX, PIN/secure-element fallback, beta evidence.

## Acceptance Criteria

- [ ] Biometric unlock on supported iOS/Android
- [ ] Jailbreak/root detection gates with clear UX on fail
- [ ] PIN / secure-element fallback per Phase 5 key hierarchy
- [ ] Evidence recorded for beta cohort ops
- [ ] FEAT/TASK-060 Done; CHANGELOG cites FEAT-060

## Scope

**In:** mobile unlock + integrity UX  
**Out:** store submission; server attestation

## Files and Crates

`mobile/`, FFI bridge as needed

## Implementation Notes

Promoted at FEAT-059 close so Task 9.4 is ready to start.

## Test Plan

- Widget/fallback tests; device-lab checklist

## Documentation Updates

- Roadmap 9.4 links; CHANGELOG on Done

## Definition of Done

- [ ] Code + tests + docs + gates + CHANGELOG
