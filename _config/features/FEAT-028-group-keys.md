# FEAT-028: Hierarchical group MGK/epoch/message keys

**ID:** FEAT-028  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Hierarchical group MGK/epoch/message keys. Sprint 5 Task 5.1.

## Behavior

Group::create/rotate_epoch/next_message_key/seal_meta.

## Architecture

group.rs.

## Public APIs / UI Surfaces

See `crates/sovereign-crypto/src/group.rs`.

## Security and Privacy

Group MGK/epoch keys and file keys zeroized; no PII in errors.

## Configuration, Limits, and TTLs

MAX_GROUP_MEMBERS=200; EPOCH_MSG_LIMIT=100; file TTL 24h; tiers <1MB / <50MB / larger.

## Testing

Unit/integration tests for Task 5.1; crypto coverage 100%.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/11_SPRINT_5_TASKS.md` Task 5.1
- Tasks: TASK-028
- Changelog: FEAT-028

## How to Operate / Debug

`cargo test -p sovereign-crypto` / `cargo test -p sovereign-storage ipfs`
