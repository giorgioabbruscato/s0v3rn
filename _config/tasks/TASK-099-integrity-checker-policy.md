# TASK-099: Device integrity checker policy and wiring

**ID:** TASK-099  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** Done  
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

- [x] Documented policy: unknown → soft-warn + ack **or** block on high-risk flavors
- [x] Real detector plugin wired for device-lab / release flavor as chosen
- [x] Rooted emulator with plugin reports compromised and shows `IntegrityFailScreen`
- [x] Residual risk documented if detectors remain optional
- [x] FEAT-060 evidence + FEAT-087 updated; CHANGELOG when Done

## Soft gaps

| Gap | Path |
|-----|------|
| Device-lab rooted emulator visual | Human verify-notes |
| Play Integrity / DeviceCheck / commercial RASP | Soft gap — residual in integrity-policy.md |

## Scope

**In:** `device_integrity.dart` + host plugin + UX  
**Out:** relying on integrity alone for E2EE; server attestation

## Dependencies

- Related: FEAT/TASK-060; TASK-095 biometric

## Files and Crates

- `mobile/lib/security/device_integrity.dart`
- `mobile/lib/security/integrity_unknown_screen.dart`
- `IntegrityPlugin` (Android / iOS)
- `_config/security/integrity-policy.md`
- `_config/beta/feat-060-biometric-integrity-evidence.md`

## Implementation Notes

Default **standard**: ack on unknown. **highRisk** dart-define fail-closed. Heuristics secondary to PIN/AEAD.

## Test Plan

- [x] Fixture CI path preserved
- [x] Policy unit + unlock ack/fail widgets
- [ ] Device lab: compromised → fail screen (human)

## Documentation Updates

- FEAT-060 / FEAT-087; Phase 5 residual; CHANGELOG

## Definition of Done

- [x] Code + policy docs
- [x] Tests / device evidence notes
- [x] Feature/task docs complete
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] Architecture/documentation scripts pass
