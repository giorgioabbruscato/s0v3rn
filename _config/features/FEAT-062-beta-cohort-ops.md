# FEAT-062: Beta cohort ops

**ID:** FEAT-062  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Roadmap Task 10.2: acquisition/runbooks, support/incident triage, capacity watch, cohort health template without PII.

## Behavior

Operator runbooks and no-PII report templates for ~1,000 beta users.

## Architecture

Docs/runbooks under `_config/`; no production cloud deploy from this feature.

## Public APIs / UI Surfaces

Operator-facing runbooks and templates only (unless noted at implement time).

## Security and Privacy

No PII in templates; no secrets in git; human-owned external actions stay waived via issues.

## Configuration, Limits, and TTLs

Documented at implement time.

## Testing

Docs gates; dry-run checklists where applicable.

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Tasks: TASK-062
- Roadmap Task 10.2

## How to Operate / Debug

1. Promote TASK-062 when starting the roadmap task.
2. Prefer local/docs-only work; no store/prod cloud automation.
