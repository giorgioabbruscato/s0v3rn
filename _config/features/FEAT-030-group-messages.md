# FEAT-030: Group message seal/open with size limit

**ID:** FEAT-030  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Group message seal/open with size limit. Sprint 5 Task 5.3.

## Behavior

seal_message/open_message; MAX_GROUP_MEMBERS=200.

## Architecture

GroupMessage.

## Public APIs / UI Surfaces

See `crates/sovereign-crypto/src/group.rs`.

## Security and Privacy

Group MGK/epoch keys and file keys zeroized; no PII in errors.

## Configuration, Limits, and TTLs

MAX_GROUP_MEMBERS=200; EPOCH_MSG_LIMIT=100; file TTL 24h; tiers <1MB / <50MB / larger.

## Testing

Unit/integration tests for Task 5.3; crypto coverage 100%.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/11_SPRINT_5_TASKS.md` Task 5.3
- Tasks: TASK-030
- Changelog: FEAT-030

## How to Operate / Debug

`cargo test -p sovereign-crypto` / `cargo test -p sovereign-storage ipfs`
