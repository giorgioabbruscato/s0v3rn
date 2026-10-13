# FEAT-053: Network load test harness

**ID:** FEAT-053  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Sprint 7 closed M6 readiness without sustained multi-peer load evidence. Post-M6 scale work needs a harness beyond FEAT-018 unit/integration coverage to measure latency under 3-hop routing and swarm failure scenarios before claiming capacity for ~1,000 beta users.

## Behavior

Happy path: harness runs multi-peer sustained load; records p50/p95 latency; scripts swarm failure/reassignment; baseline report linked from verify-notes.

Edge cases: peer down mid-load → measured recovery; overload → clear backpressure errors; no PII in reports.

## Architecture

`crates/sovereign-network/src/load_harness.rs` extends FEAT-018 `TestNetwork` with `sustained_onion_load`, `swarm_failure_reassignment`, and `run_baseline`. Local/in-process only.

## Public APIs / UI Surfaces

- `LoadConfig` / `LoadBaselineReport` / `percentile`
- `cargo test -p sovereign-network load_harness`
- `./scripts/network_load_harness.sh`
- Report: `stages/03_verify/output/network-load-baseline.md`

## Security and Privacy

No PII in load artifacts; ciphertext-sized opaque bytes only.

## Configuration, Limits, and TTLs

- `SOVEREIGN_LOAD_ROUNDS` (default 200)
- `SOVEREIGN_LOAD_PAYLOAD_LEN` (default 64, max 900)

## Testing

- Unit: percentiles, sustained load, swarm failure reassignment
- Integration: writes baseline markdown report

## Related Documents

- ADRs: `_config/architecture-decisions.md` (network / onion routing)
- Phase / sprint: `_config/phases/06_IMPLEMENTATION_ROADMAP.md` Sprint 8 Task 8.1
- Tasks: TASK-053
- Capacity plan: `_config/capacity-instrumentation-plan.md`
- Prior: FEAT-018
- Evidence: `stages/03_verify/output/verify-notes-feat-053.md`

## How to Operate / Debug

1. `./scripts/network_load_harness.sh`
2. Inspect `stages/03_verify/output/network-load-baseline.md`
3. Never run against production third-party nodes.
