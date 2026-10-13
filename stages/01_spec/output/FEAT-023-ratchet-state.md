# FEAT-023: Double Ratchet root/chain state and encrypted session store

**ID:** FEAT-023  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Double Ratchet root/chain state and encrypted session store. Sprint 4 Task 4.4.

## Behavior

Session chains + seal_session/open_session under device key.

## Architecture

ratchet + session_store in `sovereign-crypto` / `sovereign-network` as applicable.

## Public APIs / UI Surfaces

Session, seal_session, open_session.

## Security and Privacy

Secrets zeroized on drop; SPK signatures Ed25519; no PII in errors.

## Configuration, Limits, and TTLs

OPK default 100 / replenish <20; SPK 3; MAX_SKIP 1000; RESYNC_GAP 100.

## Testing

Unit/integration tests covering Task 4.4 acceptance criteria; crypto coverage 100%.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/10_SPRINT_4_TASKS.md` Task 4.4
- Tasks: TASK-023
- Changelog: FEAT-023

## How to Operate / Debug

`cargo test -p sovereign-crypto` / `cargo test -p sovereign-network prekey_dir`
