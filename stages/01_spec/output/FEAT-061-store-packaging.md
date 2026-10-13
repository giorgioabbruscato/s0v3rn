# FEAT-061: App Store / Play Store packaging readiness

**ID:** FEAT-061  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Roadmap Task 10.1: packaging readiness (codesign docs, listing assets, test-track runbooks, rollback path). **Never** automated production store upload from this repo.

## Behavior

Happy path: operators follow runbooks to produce signed artifacts and (human) upload to internal/test tracks. Agents/CI only run dry-run checklist.

## Architecture

- `_config/store/packaging-runbook.md`
- `_config/store/privacy-nutrition-labels.md`
- `_config/store/listing-assets-checklist.md`
- `_config/store/rollback-hotfix.md`
- `scripts/store_packaging_dry_run.sh` (no store APIs)

## Public APIs / UI Surfaces

Operator runbooks only.

## Security and Privacy

No secrets in repo; human upload waiver [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9).

## Configuration, Limits, and TTLs

CI `--no-codesign` remains the automated iOS path; distribution signing is host/operator-only.

## Testing

- `./scripts/store_packaging_dry_run.sh`

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Tasks: TASK-061
- Roadmap Task 10.1
- FEAT-044, FEAT-052

## How to Operate / Debug

1. `./scripts/store_packaging_dry_run.sh`
2. Human uploads per runbook; never from agent/CI.
