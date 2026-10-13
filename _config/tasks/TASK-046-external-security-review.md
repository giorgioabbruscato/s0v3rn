# TASK-046: Sprint 7 Task 7.3 — External security review pack

**ID:** TASK-046  
**Feature:** FEAT-046  
**Sprint:** Sprint 7  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Produce an external security review scope pack (threat model pointer, crates list, known soft gaps), define the engagement process, and provide a home for sign-off or findings artifacts with issues opened for findings. Hiring the auditor may remain human-owned.

## Acceptance Criteria

- [x] Scope pack written (threat model pointer, crates/modules list, known soft gaps / residual risks)
- [x] Engagement process documented (how to hire/share/receive results)
- [x] Sign-off or findings artifact path defined under `_config/` or `stages/03_verify/output/`
- [x] When review returns: issues opened for findings; triage status recorded — tracker [#6](https://github.com/giorgioabbruscato/s0v3rn/issues/6); engagement [#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5)
- [x] Pack contains no production secrets or PII
- [x] FEAT/TASK-046 ready for promote after review

## Scope

**In**

- Scope pack + process docs
- Artifact path and issue workflow
- Soft-gap inventory pointing at FEAT-044–050 residuals as applicable

**Out**

- Guaranteeing a completed paid audit within this coding sprint (engagement may be async)
- Implementing all findings (follow-up tasks)
- Full formal certification / compliance audit beyond agreed scope

## Files and Crates

`stages/03_verify/output/` or `_config/` security review pack; pointers to `_config/security.md`, architecture ADRs; no required production code changes

## Implementation Notes

Keep pack short and actionable. Reference Sprint 4 soft gap (no external sign-off). Do not embed exploit PoCs in public docs.

## Test Plan

- Reviewer (or maintainer peer) can execute engagement from pack alone
- Completeness checklist self-audit

## Documentation Updates

- Promote FEAT/TASK-046 after review
- CHANGELOG Unreleased when pack lands
- Link from Sprint 7 checklist / FEAT-052 when present

## Definition of Done

- [x] Code — N/A unless tiny doc-only scripts
- [x] Tests (Red-Green-Refactor complete) — N/A; pack completeness checklist
- [x] Coverage meets harness thresholds — unchanged
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes — N/A
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
