# TASK-061: Sprint 10 Task 10.1 — Store packaging readiness

**ID:** TASK-061  
**Feature:** FEAT-061  
**Sprint:** Sprint 10  
**Status:** Done  

## Goal

Codesign / listing / test-track / rollback packaging pack — readiness only; **no** real App Store or Play upload.

## Acceptance Criteria

- [x] Codesign beyond `--no-codesign` documented (host/operator path)
- [x] Store listing assets + privacy nutrition labels (no-PII)
- [x] Internal/test track upload **runbook** (human executes)
- [x] Rollback / hotfix packaging path recorded
- [x] Human store upload waived → [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9)
- [x] FEAT/TASK-061 Done; CHANGELOG cites FEAT-061

## Scope

**In:** runbooks, checklists, asset templates  
**Out:** live store submission; production cloud deploy

## Files and Crates

`_config/store/`, `scripts/store_packaging_dry_run.sh`

## Test Plan

- `./scripts/store_packaging_dry_run.sh`

## Documentation Updates

- Roadmap 10.1 Done; CHANGELOG FEAT-061

## Implementation Notes

Readiness pack only; human upload [#9].

## Definition of Done

- [x] Pack + docs + gates + CHANGELOG; upload remains human [#9]
