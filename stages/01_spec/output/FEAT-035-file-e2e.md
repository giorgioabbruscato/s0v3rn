# FEAT-035: File sharing e2e across tiers and erasure survival

**ID:** FEAT-035  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

File sharing e2e across tiers and erasure survival. Sprint 5 Task 5.8.

## Behavior

files_e2e small/medium/large + 3-loss recovery.

## Architecture

tests/files_e2e.rs.

## Public APIs / UI Surfaces

See `crates/sovereign-crypto/tests/files_e2e.rs`.

## Security and Privacy

Group MGK/epoch keys and file keys zeroized; no PII in errors.

## Configuration, Limits, and TTLs

MAX_GROUP_MEMBERS=200; EPOCH_MSG_LIMIT=100; file TTL 24h; tiers <1MB / <50MB / larger.

## Testing

Unit/integration tests for Task 5.8; crypto coverage 100%.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/11_SPRINT_5_TASKS.md` Task 5.8
- Tasks: TASK-035
- Changelog: FEAT-035

## How to Operate / Debug

`cargo test -p sovereign-crypto` / `cargo test -p sovereign-storage ipfs`
