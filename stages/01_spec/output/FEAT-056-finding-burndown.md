# FEAT-056: External-review finding burn-down

**ID:** FEAT-056  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Sprint 7/FEAT-046 and FEAT-055 create an intake path for security findings. Task 8.4 needs triage so Critical/High are closed or risk-accepted and Medium/Low are owned.

## Behavior

Happy path: triage all open security findings; Critical/High closed or waived with documented acceptance; Medium/Low owned with target sprint/backlog.

## Architecture

GitHub issues + FEAT-046/#6/#7 trackers; cadence from FEAT-055.

## Public APIs / UI Surfaces

- Triage notes under `stages/03_verify/output/`
- Issue dispositions

## Security and Privacy

No secrets in triage notes; residual risk explicit.

## Configuration, Limits, and TTLs

None beyond issue severity labels and FEAT-055 quarterly windows.

## Testing

- Docs gates; triage notes link valid issue URLs
- No code coverage requirement for pure triage

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Tasks: TASK-056
- Prior: FEAT-046, FEAT-055
- Roadmap Task 8.4

## How to Operate / Debug

1. Promote TASK-056; triage open `security` / sev:* issues.
2. Record dispositions in verify-notes.
