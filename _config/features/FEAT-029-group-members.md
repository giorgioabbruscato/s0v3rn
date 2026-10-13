# FEAT-029: Add/remove members with epoch rotation

**ID:** FEAT-029  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Add/remove members with epoch rotation. Sprint 5 Task 5.2.

## Behavior

add_member/remove_member/set_admin rotate keys.

## Architecture

group membership APIs.

## Public APIs / UI Surfaces

See `crates/sovereign-crypto/src/group.rs`.

## Security and Privacy

Group MGK/epoch keys and file keys zeroized; no PII in errors.

## Configuration, Limits, and TTLs

MAX_GROUP_MEMBERS=200; EPOCH_MSG_LIMIT=100; file TTL 24h; tiers <1MB / <50MB / larger.

## Testing

Unit/integration tests for Task 5.2; crypto coverage 100%.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/11_SPRINT_5_TASKS.md` Task 5.2
- Tasks: TASK-029
- Changelog: FEAT-029

## How to Operate / Debug

`cargo test -p sovereign-crypto` / `cargo test -p sovereign-storage ipfs`
