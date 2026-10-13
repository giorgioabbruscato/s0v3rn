# FEAT-021: X3DH shared-secret agreement with OPK fallback

**ID:** FEAT-021  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

X3DH shared-secret agreement with OPK fallback. Sprint 4 Task 4.2.

## Behavior

initiate/respond match; OPK single-use; SPK-only fallback when OPK exhausted.

## Architecture

x3dh module in `sovereign-crypto` / `sovereign-network` as applicable.

## Public APIs / UI Surfaces

x3dh_initiate, x3dh_respond, X3DHInitiation.

## Security and Privacy

Secrets zeroized on drop; SPK signatures Ed25519; no PII in errors.

## Configuration, Limits, and TTLs

OPK default 100 / replenish <20; SPK 3; MAX_SKIP 1000; RESYNC_GAP 100.

## Testing

Unit/integration tests covering Task 4.2 acceptance criteria; crypto coverage 100%.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/10_SPRINT_4_TASKS.md` Task 4.2
- Tasks: TASK-021
- Changelog: FEAT-021

## How to Operate / Debug

`cargo test -p sovereign-crypto` / `cargo test -p sovereign-network prekey_dir`
