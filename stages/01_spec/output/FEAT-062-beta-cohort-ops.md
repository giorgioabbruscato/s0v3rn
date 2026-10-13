# FEAT-062: Beta cohort ops

**ID:** FEAT-062  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Roadmap Task 10.2: acquisition/runbooks, support/incident triage, capacity watch, cohort health template without PII — without live recruiting from engineering.

## Behavior

Operators follow acquisition/support/capacity packs; weekly health report uses aggregates only. Live recruit is human-waived.

## Architecture

- `_config/beta/cohort-acquisition-runbook.md`
- `_config/beta/support-incident-triage.md`
- `_config/beta/capacity-watch.md`
- `_config/beta/cohort-health-report-template.md`
- `scripts/cohort_ops_dry_run.sh`
- Baselines: FEAT-053 `network-load-baseline.md`

## Public APIs / UI Surfaces

Operator runbooks/templates only.

## Security and Privacy

No PII in templates; never log PIN/mnemonic/ciphertext bodies; acquisition not automated.

## Configuration, Limits, and TTLs

Watch thresholds in `capacity-watch.md`; planning targets in `capacity-instrumentation-plan.md`.

## Testing

- `./scripts/cohort_ops_dry_run.sh`

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Tasks: TASK-062
- Roadmap Task 10.2
- Human acquisition waiver: [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9)

## How to Operate / Debug

1. `./scripts/cohort_ops_dry_run.sh`
2. Humans execute acquisition per runbook; agents must not recruit.
