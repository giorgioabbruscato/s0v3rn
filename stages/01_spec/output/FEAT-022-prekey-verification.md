# FEAT-022: SPK signature verification and MITM rejection

**ID:** FEAT-022  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

SPK signature verification and MITM rejection. Sprint 4 Task 4.3.

## Behavior

verify_signatures; reject_mitm; <500ms verify.

## Architecture

prekey/x3dh verify paths in `sovereign-crypto` / `sovereign-network` as applicable.

## Public APIs / UI Surfaces

PreKeyBundle::verify_signatures, reject_mitm.

## Security and Privacy

Secrets zeroized on drop; SPK signatures Ed25519; no PII in errors.

## Configuration, Limits, and TTLs

OPK default 100 / replenish <20; SPK 3; MAX_SKIP 1000; RESYNC_GAP 100.

## Testing

Unit/integration tests covering Task 4.3 acceptance criteria; crypto coverage 100%.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/10_SPRINT_4_TASKS.md` Task 4.3
- Tasks: TASK-022
- Changelog: FEAT-022

## How to Operate / Debug

`cargo test -p sovereign-crypto` / `cargo test -p sovereign-network prekey_dir`
