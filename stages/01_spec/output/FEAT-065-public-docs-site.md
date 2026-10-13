# FEAT-065: Public docs site + self-host quickstart

**ID:** FEAT-065  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Roadmap Task 10.5: public docs (architecture, threat model, self-host) and polished Docker quickstart.

## Behavior

Docs site content + quickstart polish; publishing may be human-owned.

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
- Tasks: TASK-065
- Roadmap Task 10.5

## How to Operate / Debug

1. Promote TASK-065 when starting the roadmap task.
2. Prefer local/docs-only work; no store/prod cloud automation.
