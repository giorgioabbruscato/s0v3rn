# FEAT-026: X3DH→Ratchet e2e with 1000 messages and secrecy checks

**ID:** FEAT-026  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

X3DH→Ratchet e2e with 1000 messages and secrecy checks. Sprint 4 Task 4.7.

## Behavior

session <1s; 1000 msgs; FS replay fail; PCS continue.

## Architecture

integration tests in `sovereign-crypto` / `sovereign-network` as applicable.

## Public APIs / UI Surfaces

session_e2e tests.

## Security and Privacy

Secrets zeroized on drop; SPK signatures Ed25519; no PII in errors.

## Configuration, Limits, and TTLs

OPK default 100 / replenish <20; SPK 3; MAX_SKIP 1000; RESYNC_GAP 100.

## Testing

Unit/integration tests covering Task 4.7 acceptance criteria; crypto coverage 100%.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/10_SPRINT_4_TASKS.md` Task 4.7
- Tasks: TASK-026
- Changelog: FEAT-026

## How to Operate / Debug

`cargo test -p sovereign-crypto` / `cargo test -p sovereign-network prekey_dir`
