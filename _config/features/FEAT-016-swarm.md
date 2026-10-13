# FEAT-016: Hash-based swarm assignment with Reed-Solomon (7,4)

**ID:** FEAT-016  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Offline message availability requires a rotating 7-node swarm with reconstruction from any 4 nodes (Sprint 3 Task 3.3).

## Behavior

`Swarm::for_user` picks 7 directory nodes by keyed hash for a 24h epoch. `rs_encode` / `rs_decode` implement RS(7,4) over framed payloads.

## Architecture

Module `swarm` in `sovereign-network`.

## Public APIs / UI Surfaces

`Swarm`, `rs_encode`, `rs_decode`, `SWARM_SIZE`, `ROTATION_PERIOD`.

## Security and Privacy

Opaque sovereign ids and node ids only.

## Configuration, Limits, and TTLs

7 nodes; RS 4+3; rotation 24h.

## Testing

Unit tests for size, rotation change, decode with 3 missing shards.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/09_SPRINT_3_TASKS.md` Task 3.3
- Tasks: TASK-016
- Changelog: FEAT-016

## How to Operate / Debug

`cargo test -p sovereign-network swarm`
