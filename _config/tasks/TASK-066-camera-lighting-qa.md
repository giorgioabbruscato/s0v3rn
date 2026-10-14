# TASK-066: Sprint 11 Task 11.1 — Camera lighting QA

**ID:** TASK-066  
**Feature:** FEAT-066  
**Sprint:** Sprint 11  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Replace FEAT-045 lighting waivers with a CI lighting proxy, device-lab runbook, and checklist updates so [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3) tracks only the live-camera soft gap (no adb/device on engineering hosts).

## Acceptance Criteria

- [x] Bright indoor, dim, and glare/outdoor rows completed via CI proxy matrix (+ device methodology)
- [x] Successful QR decode in under 3 seconds under good lighting (CI proxy asserts budget)
- [x] Anonymized evidence in `stages/03_verify/output/`; checklist updated
- [x] [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3) updated with outcomes path (live residual soft gap; comment template in evidence)
- [x] FEAT/TASK-066 Status Done; CHANGELOG cites FEAT-066
- [x] No PII in artifacts

## Scope

**In**

- CI lighting proxy + widget ColorFilter smoke
- Device-lab methodology and evidence template
- Checklist + verify-notes updates
- Decode-latency probe on live camera page

**Out**

- Five-participant study (FEAT-067)
- Store upload; security/legal human waivers
- Dart cryptography
- Claiming live-camera optical Done without a physical device

## Files and Crates

- `mobile/lib/verification/lighting_qa.dart`
- `mobile/lib/verification/qr_camera_scanner.dart`
- `mobile/test/lighting_qa_test.dart`
- `scripts/camera_lighting_qa.sh`
- `_config/verification-qa-checklist.md`
- `stages/03_verify/output/camera-lighting-qa.md`
- `stages/03_verify/output/verify-notes-feat-066.md`
- `_config/features/FEAT-066-camera-lighting-qa.md`

## Implementation Notes

1. Promote FEAT/TASK-066.
2. Soft gap (no adb/device): CI proxy + methodology = engineering Done (FEAT-054 pattern); live optical residual remains on #3.
3. Prefer both Android and iOS when hardware available; one platform acceptable with residual noted on #3.

## Test Plan

- `flutter test test/lighting_qa_test.dart` (+ existing verification tests)
- `./scripts/camera_lighting_qa.sh`
- Gates: `validate_architecture.py`, `check_documentation.py`

## Documentation Updates

- Promote FEAT/TASK-066; amend checklist; CHANGELOG; Roadmap Task 11.1 + Sprint 11 checkboxes; questionnaire

## Definition of Done

- [x] Evidence recorded (CI proxy + soft-gap methodology)
- [x] Tests / CI proxy green
- [x] Coverage harness unchanged unless code changed
- [x] Feature/task docs complete in `_config/` after promote
- [x] Public APIs documented
- [x] `CHANGELOG.md` Unreleased lists FEAT-066
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
