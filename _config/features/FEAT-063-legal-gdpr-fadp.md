# FEAT-063: Legal / GDPR–FADP review pack

**ID:** FEAT-063  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Roadmap Task 10.3: legal review pack; DPIA/processing records; retention/deletion/export claims. Counsel finalization human [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8).

## Behavior

Engineering evidence pack ready for counsel; no substitute for legal sign-off.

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
- Tasks: TASK-063
- Roadmap Task 10.3

## How to Operate / Debug

1. Promote TASK-063 when starting the roadmap task.
2. Prefer local/docs-only work; no store/prod cloud automation.
