# FEAT-019: Cover traffic foundation (modes, battery, Wi-Fi)

**ID:** FEAT-019  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Cover traffic hides real messages. Task 3.6 needs Max/Balanced/Power modes with battery and Wi-Fi gates and onion-sized cover blobs.

## Behavior

`CoverPolicy::should_emit` enforces battery ≥20% and optional Wi-Fi-only. `cover_blob` returns 4096-byte packets matching onion length. Mode battery impacts: Max -40%, Balanced -15%, Power -5%.

## Architecture

Module `cover` in `sovereign-network`.

## Public APIs / UI Surfaces

`CoverMode`, `CoverPolicy`.

## Security and Privacy

Cover blobs carry no PII; length matches onion packets.

## Configuration, Limits, and TTLs

Disable below 20% battery; wifi_only flag.

## Testing

Unit tests for impacts, battery gate, wifi_only, blob size.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/09_SPRINT_3_TASKS.md` Task 3.6
- Tasks: TASK-019
- Changelog: FEAT-019

## How to Operate / Debug

`cargo test -p sovereign-network cover`
