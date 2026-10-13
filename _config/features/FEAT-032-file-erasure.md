# FEAT-032: Reed-Solomon Medium RS(7,4) and Large RS(10,7)

**ID:** FEAT-032  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Reed-Solomon Medium RS(7,4) and Large RS(10,7). Sprint 5 Task 5.5.

## Behavior

erase_medium/recover_medium/erase_large/recover_large.

## Architecture

files erasure helpers.

## Public APIs / UI Surfaces

See `crates/sovereign-crypto/src/files.rs`.

## Security and Privacy

Group MGK/epoch keys and file keys zeroized; no PII in errors.

## Configuration, Limits, and TTLs

MAX_GROUP_MEMBERS=200; EPOCH_MSG_LIMIT=100; file TTL 24h; tiers <1MB / <50MB / larger.

## Testing

Unit/integration tests for Task 5.5; crypto coverage 100%.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/11_SPRINT_5_TASKS.md` Task 5.5
- Tasks: TASK-032
- Changelog: FEAT-032

## How to Operate / Debug

`cargo test -p sovereign-crypto` / `cargo test -p sovereign-storage ipfs`
