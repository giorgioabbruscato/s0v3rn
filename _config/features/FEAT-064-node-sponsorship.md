# FEAT-064: Node sponsorship / adoption program

**ID:** FEAT-064  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Roadmap Task 10.4: sponsorship materials, operator onboarding, success metrics without PII.

## Behavior

Program pack ready for human outreach; no automated sponsor/operator recruitment from engineering.

## Architecture

- `_config/sponsorship/program-overview.md`
- `_config/sponsorship/operator-onboarding-checklist.md`
- `_config/sponsorship/success-metrics.md`
- `scripts/sponsorship_pack_dry_run.sh`

## Public APIs / UI Surfaces

Operator checklists and metrics templates only.

## Security and Privacy

No PII in metrics; keys never in git; follows GDPR ops notes.

## Configuration, Limits, and TTLs

Deployment minimums per `_config/deployment.md`; capacity watch shared with FEAT-062.

## Testing

- `./scripts/sponsorship_pack_dry_run.sh`

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Tasks: TASK-064
- Human outreach: [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9)
- Roadmap Task 10.4

## How to Operate / Debug

1. `./scripts/sponsorship_pack_dry_run.sh`
2. Humans run outreach; agents must not.
