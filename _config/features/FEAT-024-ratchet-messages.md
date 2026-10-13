# FEAT-024: AES-256-GCM seal/open with out-of-order buffering

**ID:** FEAT-024  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

AES-256-GCM seal/open with out-of-order buffering. Sprint 4 Task 4.5.

## Behavior

seal/open <50ms; skip buffer up to 1000.

## Architecture

Session::seal/open in `sovereign-crypto` / `sovereign-network` as applicable.

## Public APIs / UI Surfaces

RatchetMessage, Session::seal, Session::open.

## Security and Privacy

Secrets zeroized on drop; SPK signatures Ed25519; no PII in errors.

## Configuration, Limits, and TTLs

OPK default 100 / replenish <20; SPK 3; MAX_SKIP 1000; RESYNC_GAP 100.

## Testing

Unit/integration tests covering Task 4.5 acceptance criteria; crypto coverage 100%.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/10_SPRINT_4_TASKS.md` Task 4.5
- Tasks: TASK-024
- Changelog: FEAT-024

## How to Operate / Debug

`cargo test -p sovereign-crypto` / `cargo test -p sovereign-network prekey_dir`
