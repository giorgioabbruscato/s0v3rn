# FEAT-020: Pre-key pool generation

**ID:** FEAT-020  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Pre-key pool generation, replenishment, and swarm directory upload/download. Sprint 4 Task 4.1.

## Behavior

PreKeyBundle::generate (100 OPK / 3 SPK), replenish below 20, PreKeyDirectory upload/download/consume_opk.

## Architecture

prekey + PreKeyDirectory in `sovereign-crypto` / `sovereign-network` as applicable.

## Public APIs / UI Surfaces

PreKeyBundle, PreKeySecrets, PreKeyDirectory.

## Security and Privacy

Secrets zeroized on drop; SPK signatures Ed25519; no PII in errors.

## Configuration, Limits, and TTLs

OPK default 100 / replenish <20; SPK 3; MAX_SKIP 1000; RESYNC_GAP 100.

## Testing

Unit/integration tests covering Task 4.1 acceptance criteria; crypto coverage 100%.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/10_SPRINT_4_TASKS.md` Task 4.1
- Tasks: TASK-020
- Changelog: FEAT-020

## How to Operate / Debug

`cargo test -p sovereign-crypto` / `cargo test -p sovereign-network prekey_dir`
