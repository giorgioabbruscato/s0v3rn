# FEAT-034: Group chat e2e with add/remove during conversation

**ID:** FEAT-034  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Group chat e2e with add/remove during conversation. Sprint 5 Task 5.7.

## Behavior

group_e2e five members 100 messages.

## Architecture

tests/group_e2e.rs.

## Public APIs / UI Surfaces

See `crates/sovereign-crypto/tests/group_e2e.rs`.

## Security and Privacy

Group MGK/epoch keys and file keys zeroized; no PII in errors.

## Configuration, Limits, and TTLs

MAX_GROUP_MEMBERS=200; EPOCH_MSG_LIMIT=100; file TTL 24h; tiers <1MB / <50MB / larger.

## Testing

Unit/integration tests for Task 5.7; crypto coverage 100%.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/11_SPRINT_5_TASKS.md` Task 5.7
- Tasks: TASK-034
- Changelog: FEAT-034

## How to Operate / Debug

`cargo test -p sovereign-crypto` / `cargo test -p sovereign-storage ipfs`
