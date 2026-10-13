# TASK-045: Sprint 7 Task 7.2 — Verification manual QA

**ID:** TASK-045  
**Feature:** FEAT-045  
**Sprint:** Sprint 7  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Wire (or document the path to) a camera scanner plugin for identity verification, complete the Camera/lighting and 5-participant sections of the verification QA checklist, file issues for findings, and ensure study artifacts contain no PII.

## Acceptance Criteria

- [ ] Camera plugin wired for scan path, or simulate→plugin path documented with working plugin integration
- [ ] Camera/lighting checklist items completed (or waived with issue links)
- [ ] 5-participant user testing checklist items completed (or waived with issue links)
- [ ] Issues filed for feedback/findings; no PII in artifacts
- [ ] Existing `flutter test` still green (simulate-scan for CI)
- [ ] FEAT/TASK-045 ready for promote after review

## Scope

**In**

- Plugin wiring or documented integration path under `mobile/`
- Manual QA execution and verify-notes / issue evidence
- Checklist updates for Camera/lighting and User testing sections

**Out**

- External formal security audit (FEAT-046)
- Device APK/iOS CI builds (FEAT-044)
- Real WebRTC video verify

## Files and Crates

`mobile/lib/verification/`, `mobile/pubspec.yaml`, `_config/verification-qa-checklist.md`, verify-notes under `stages/03_verify/output/`

## Implementation Notes

Prefer `mobile_scanner` or project-chosen equivalent. Keep `VerificationBridge` as the sole crypto data source. Follow FEAT-011 security notes. No Dart crypto libraries.

## Test Plan

- Automated: `flutter test` (simulate-scan)
- Manual: lighting matrix + 5 anonymized participants

## Documentation Updates

- Promote FEAT/TASK-045 after review
- Checklist sections checked
- CHANGELOG Unreleased on implementation

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete) — automated suite green; manual evidence filed
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes — Dart public APIs documented as applicable
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
