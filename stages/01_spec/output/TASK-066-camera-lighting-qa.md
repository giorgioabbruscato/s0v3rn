# TASK-066: Sprint 11 Task 11.1 — Camera lighting QA

**ID:** TASK-066  
**Feature:** FEAT-066  
**Sprint:** Sprint 11  
**Status:** Done (promoted to `_config/tasks/TASK-066-camera-lighting-qa.md`)  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Replace FEAT-045 lighting waivers with real-device bright/dim/glare evidence so [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3) can close and the verification checklist Camera/lighting section is evidenced.

## Acceptance Criteria

- [ ] Bright indoor, dim, and glare/outdoor rows completed on physical device(s)
- [ ] Successful QR decode in under 3 seconds under good lighting
- [ ] Anonymized evidence in `stages/03_verify/output/`; checklist updated
- [ ] [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3) closed or updated with outcomes
- [ ] FEAT/TASK-066 Status Done; CHANGELOG cites FEAT-066
- [ ] No PII in artifacts

## Scope

**In**

- Device-lab lighting matrix execution and documentation
- Checklist + verify-notes updates
- Minor UX/plugin fixes if decode fails under bright indoor only

**Out**

- Five-participant study (FEAT-067)
- Store upload; security/legal human waivers
- Dart cryptography

## Files and Crates

- `mobile/lib/verification/`
- `_config/verification-qa-checklist.md`
- `stages/03_verify/output/verify-notes-feat-066.md` (new)
- `_config/features/FEAT-066-camera-lighting-qa.md` (after promote)

## Implementation Notes

1. Promote FEAT/TASK-066 after review.
2. Use FEAT-044/051 install path; live `mobile_scanner` (not simulate) for Done claims.
3. Prefer both Android and iOS; one platform acceptable with residual noted on #3.
4. TDD only if code fix needed; otherwise evidence-first task.

## Test Plan

- Manual lighting matrix per checklist
- `flutter test` (simulate-scan) remains green

## Documentation Updates

- Promote FEAT/TASK-066; amend checklist; CHANGELOG; close #3 comment; Roadmap Task 11.1 checkboxes

## Definition of Done

- [ ] Evidence recorded (code only if fix required)
- [ ] Tests / CI proxy green
- [ ] Coverage harness unchanged unless code changed
- [ ] Feature/task docs complete in `_config/` after promote
- [ ] Public APIs unchanged or documented if touched
- [ ] `CHANGELOG.md` Unreleased lists FEAT-066
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
