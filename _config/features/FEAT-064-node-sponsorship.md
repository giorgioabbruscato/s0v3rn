# FEAT-064: Node sponsorship / adoption program

**ID:** FEAT-064  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Roadmap Task 10.4: sponsorship materials, operator onboarding, success metrics without PII.

## Behavior

Program materials and onboarding checklist ready for human outreach.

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
- Tasks: TASK-064
- Roadmap Task 10.4

## How to Operate / Debug

1. Promote TASK-064 when starting the roadmap task.
2. Prefer local/docs-only work; no store/prod cloud automation.
