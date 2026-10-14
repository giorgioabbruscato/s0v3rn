# TASK-099: Device integrity checker policy and wiring

**ID:** TASK-099  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** In progress  
**Priority:** Medium  
**Audit findings:** M-14  
**MASVS:** MASVS-RESILIENCE-1 (optional)  
**Owner area:** mobile  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Decide and implement a fail policy for missing integrity plugins (`unknown` today soft-opens), and wire real jailbreak/root detectors for high-risk builds without treating resilience as a primary control.

## Problem summary

`HostIntegrityChecker` without `channelInvoke` returns `unknown` and does not set `isBlocked` (only `compromised` blocks). Phase 5 jailbreak detection is not on device.

## Acceptance Criteria

- [ ] Documented policy: unknown → soft-warn + ack **or** block on high-risk flavors
- [ ] Real detector plugin wired for device-lab / release flavor as chosen
- [ ] Rooted emulator with plugin reports compromised and shows `IntegrityFailScreen`
- [ ] Residual risk documented if detectors remain optional
- [ ] FEAT-060 evidence + FEAT-087 updated; CHANGELOG when Done

## Scope

**In:** `device_integrity.dart` + host plugin + UX  
**Out:** relying on integrity alone for E2EE; server attestation

## Dependencies

- Related: FEAT/TASK-060; TASK-095 biometric

## Files and Crates

- `mobile/lib/security/device_integrity.dart`
- `_config/beta/feat-060-biometric-integrity-evidence.md`

## Implementation Notes

Do not over-rely on resilience; keep PIN/AEAD and network hardening primary.

## Test Plan

- Fixture CI path preserved
- Device lab: compromised → fail screen

## Documentation Updates

- FEAT-060 / FEAT-087; Phase 5 residual; CHANGELOG

## Definition of Done

- [ ] Code + policy docs
- [ ] Tests / device evidence
- [ ] Feature/task docs complete
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] Architecture/documentation scripts pass
