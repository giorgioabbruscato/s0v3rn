# Task template

Copy to `_config/tasks/TASK-XXX-<slug>.md` (or draft under `stages/01_spec/output/` then promote). Keep every heading. Replace bracketed text. Every task must reference a `FEAT-XXX`.

# TASK-XXX: [Short title]

**ID:** TASK-XXX  
**Feature:** FEAT-XXX  
**Sprint:** [e.g. Sprint 1 / none]  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

One paragraph: what this task delivers.

## Acceptance Criteria

Testable bullets. A reviewer can check each item without guessing.

- [ ]

## Scope

**In**

- 

**Out**

- 

## Files and Crates

Expected paths (`crates/sovereign-crypto`, `server/src/modules/...`, `mobile/lib/...`).

## Implementation Notes

Steps a new contributor can follow. Link ADRs if the approach is constrained.

## Test Plan

Unit, integration, and (if needed) e2e cases. TDD: tests are written first.

## Documentation Updates

Feature docs to create or amend (`_config/features/FEAT-XXX-...`). Other markdown (`CHANGELOG.md`, rustdoc).

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
