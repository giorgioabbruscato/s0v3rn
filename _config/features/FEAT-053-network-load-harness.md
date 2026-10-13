# FEAT-053: Network load test harness

**ID:** FEAT-053  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Sprint 7 closed M6 readiness without sustained multi-peer load evidence. Post-M6 scale work needs a harness beyond FEAT-018 unit/integration coverage to measure latency under 3-hop routing and swarm failure scenarios before claiming capacity for ~1,000 beta users.

## Behavior

Happy path: harness runs multi-peer sustained load; records p50/p95 latency; scripts swarm failure/reassignment; baseline report linked from verify-notes.

Edge cases: peer down mid-load → measured recovery; overload → clear backpressure errors; no PII in reports.

## Architecture

Extends `sovereign-network` / test harness patterns from FEAT-018. Local/compose only for CI; no cloud prod load against third parties without consent.

## Public APIs / UI Surfaces

- CLI or `cargo test` / script entrypoint for load scenarios
- Report artifact under `stages/03_verify/output/`

## Security and Privacy

No PII in load artifacts; ciphertext-only traffic.

## Configuration, Limits, and TTLs

Document peer count, message rate, duration via env/TOML.

## Testing

- Multi-peer sustained load
- Swarm failure / reassignment scripted
- Baseline p50/p95 report

## Related Documents

- ADRs: `_config/architecture-decisions.md` (network / onion routing)
- Phase / sprint: `_config/phases/06_IMPLEMENTATION_ROADMAP.md` Sprint 8 Task 8.1
- Tasks: TASK-053
- Capacity plan: `_config/capacity-instrumentation-plan.md`
- Prior: FEAT-018

## How to Operate / Debug

1. Promote TASK-053; implement harness under Sprint 8.
2. Run locally/compose; attach report to verify-notes.
3. Never run destructive load against production third-party nodes.
