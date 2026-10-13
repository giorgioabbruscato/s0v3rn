# FEAT-017: Swarm message storage, poll, TTL, and ACKs

**ID:** FEAT-017  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Offline recipients need encrypted messages held on the swarm with TTL expiry, polling, and delivery ACKs (Sprint 3 Task 3.4).

## Behavior

`SwarmStore::store` RS-encodes ciphertext onto all 7 swarm nodes. `retrieve` succeeds with ≥4 online shards. `purge_expired` auto-deletes. `poll` lists pending ids; `ack` clears the offline queue entry.

## Architecture

Module `storage` in `sovereign-network` using `swarm::rs_encode` / `rs_decode`.

## Public APIs / UI Surfaces

`SwarmStore`, `StoredMessage`, `DEFAULT_MESSAGE_TTL`.

## Security and Privacy

Stores opaque ciphertext only; no PII; message/recipient ids must be opaque digests.

## Configuration, Limits, and TTLs

Default TTL 24h. Need ≥4 shards to retrieve.

## Testing

Unit tests: 7-node store, 4-node retrieve, TTL purge, poll/ack, <4 fail.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/09_SPRINT_3_TASKS.md` Task 3.4
- Tasks: TASK-017
- Changelog: FEAT-017

## How to Operate / Debug

`cargo test -p sovereign-network storage`
