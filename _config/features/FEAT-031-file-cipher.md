# FEAT-031: AES-GCM file encryption with chunking and progress

**ID:** FEAT-031  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

AES-GCM file encryption with chunking and progress. Sprint 5 Task 5.4.

## Behavior

encrypt_file/decrypt_file/encrypt_file_with_progress; derived file key.

## Architecture

files.rs.

## Public APIs / UI Surfaces

See `crates/sovereign-crypto/src/files.rs`.

## Security and Privacy

Group MGK/epoch keys and file keys zeroized; no PII in errors.

## Configuration, Limits, and TTLs

MAX_GROUP_MEMBERS=200; EPOCH_MSG_LIMIT=100; file TTL 24h; tiers <1MB / <50MB / larger.

## Testing

Unit/integration tests for Task 5.4; crypto coverage 100%.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/11_SPRINT_5_TASKS.md` Task 5.4
- Tasks: TASK-031
- Changelog: FEAT-031

## How to Operate / Debug

`cargo test -p sovereign-crypto` / `cargo test -p sovereign-storage ipfs`
