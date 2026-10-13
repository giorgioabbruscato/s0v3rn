# FEAT-018: Ten-node testnet harness and load checks

**ID:** FEAT-018  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Sprint 3 Task 3.5 needs a reproducible in-process test network to measure onion latency, survive node failures, and load-store messages.

## Behavior

`TestNetwork::new_ten_nodes` builds 10 relays. `send_onion_e2e` measures latency (<2s). `fail_nodes(3)` still allows alternate routes. `load_store_messages(1000)` exercises swarm storage. Optional RSS sampling via `sample_rss_bytes`.

## Architecture

Module `testnet` in `sovereign-network`.

## Public APIs / UI Surfaces

`TestNetwork`, `TESTNET_NODES`, `sample_rss_bytes`.

## Security and Privacy

Synthetic ids only; no PII.

## Configuration, Limits, and TTLs

10 nodes; p95 latency target <2s for standard payload in unit test.

## Testing

Unit tests for e2e latency, 3 failures, 1000 stores.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/09_SPRINT_3_TASKS.md` Task 3.5
- Tasks: TASK-018
- Changelog: FEAT-018

## How to Operate / Debug

`cargo test -p sovereign-network testnet`
