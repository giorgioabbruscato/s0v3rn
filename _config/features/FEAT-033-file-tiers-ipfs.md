# FEAT-033: File size tiers and IPFS stub with TTL

**ID:** FEAT-033  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

File size tiers and IPFS stub with TTL. Sprint 5 Task 5.6.

## Behavior

FileTier selection; IpfsStub put/get/delete/TTL.

## Architecture

files + IpfsStub.

## Public APIs / UI Surfaces

See `crates/sovereign-crypto/src/files.rs, crates/sovereign-storage/src/ipfs.rs`.

## Security and Privacy

Group MGK/epoch keys and file keys zeroized; no PII in errors.

## Configuration, Limits, and TTLs

MAX_GROUP_MEMBERS=200; EPOCH_MSG_LIMIT=100; file TTL 24h; tiers <1MB / <50MB / larger.

## Testing

Unit/integration tests for Task 5.6; crypto coverage 100%.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/11_SPRINT_5_TASKS.md` Task 5.6
- Tasks: TASK-033
- Changelog: FEAT-033

## How to Operate / Debug

`cargo test -p sovereign-crypto` / `cargo test -p sovereign-storage ipfs`
