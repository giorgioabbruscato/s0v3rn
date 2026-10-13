# FEAT-025: Soft resync for gaps and hard fail beyond MAX_SKIP

**ID:** FEAT-025  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Soft resync for gaps and hard fail beyond MAX_SKIP. Sprint 4 Task 4.6.

## Behavior

try_resync; gap>100 soft skip; gap>1000 SessionFailed.

## Architecture

Session::try_resync in `sovereign-crypto` / `sovereign-network` as applicable.

## Public APIs / UI Surfaces

Session::try_resync.

## Security and Privacy

Secrets zeroized on drop; SPK signatures Ed25519; no PII in errors.

## Configuration, Limits, and TTLs

OPK default 100 / replenish <20; SPK 3; MAX_SKIP 1000; RESYNC_GAP 100.

## Testing

Unit/integration tests covering Task 4.6 acceptance criteria; crypto coverage 100%.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/10_SPRINT_4_TASKS.md` Task 4.6
- Tasks: TASK-025
- Changelog: FEAT-025

## How to Operate / Debug

`cargo test -p sovereign-crypto` / `cargo test -p sovereign-network prekey_dir`
