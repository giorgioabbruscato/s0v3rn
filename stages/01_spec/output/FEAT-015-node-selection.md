# FEAT-015: Relay node selection with diversity and reputation

**ID:** FEAT-015  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Onion routes need diverse, reputable relays. Task 3.2 requires DHT-style lookup, geographic diversity, reputation filtering, caching, and failure handling.

## Behavior

`NodeDirectory` stores relays, performs XOR-distance DHT lookup stubs, selects 3 hops preferring distinct regions and reputation ≥40, caches routes, and drops failed nodes.

## Architecture

Module `route` in `sovereign-network` (depends on `sovereign-crypto` / `sovereign-protocol` per Allowed edges).

## Public APIs / UI Surfaces

`NodeDirectory::select_route`, `RelayNode`, `Route::public_keys`.

## Security and Privacy

Opaque node ids only; no PII/geo finer than coarse region tags.

## Configuration, Limits, and TTLs

`MIN_REPUTATION=40`; cache TTL 300s; exactly 3 hops.

## Testing

Unit tests for diversity, reputation filter, failure retry, cache, <500ms selection.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/09_SPRINT_3_TASKS.md` Task 3.2
- Tasks: TASK-015
- Changelog: FEAT-015

## How to Operate / Debug

`cargo test -p sovereign-network route`
