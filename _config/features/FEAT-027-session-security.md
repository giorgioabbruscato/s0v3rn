# FEAT-027: Fuzz-style X3DH mutations and timing sanity checks

**ID:** FEAT-027  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Fuzz-style X3DH mutations and timing sanity checks. Sprint 4 Task 4.8.

## Behavior

10k tamper fuzz; open failure batch; no key leakage in errors.

## Architecture

session_security tests + audit note in `sovereign-crypto` / `sovereign-network` as applicable.

## Public APIs / UI Surfaces

session_security tests.

## Security and Privacy

Secrets zeroized on drop; SPK signatures Ed25519; no PII in errors.

## Configuration, Limits, and TTLs

OPK default 100 / replenish <20; SPK 3; MAX_SKIP 1000; RESYNC_GAP 100.

## Testing

Unit/integration tests covering Task 4.8 acceptance criteria; crypto coverage 100%.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/10_SPRINT_4_TASKS.md` Task 4.8
- Tasks: TASK-027
- Changelog: FEAT-027

## How to Operate / Debug

`cargo test -p sovereign-crypto` / `cargo test -p sovereign-network prekey_dir`
