# TASK-015: Node selection algorithm (DHT stub, diversity, cache)

**ID:** TASK-015  
**Feature:** FEAT-015  
**Sprint:** Sprint 3  
**Status:** Done  

## Goal

Implement Sprint 3 Task 3.2 route selection in `sovereign-network`.

## Acceptance Criteria

- [x] DHT-style lookup orders candidates by id distance
- [x] Prefer geographic diversity across 3 hops
- [x] Skip low reputation (<40)
- [x] Cache routes with TTL; invalidate on hop failure
- [x] Selection completes under 500ms in unit test
- [x] Gates + CHANGELOG

## Scope

**In:** `route.rs`  
**Out:** Real networked DHT

## Files and Crates

`crates/sovereign-network/src/route.rs`, FEAT/TASK-015, CHANGELOG

## Implementation Notes

In-memory directory simulates DHT results.

## Test Plan

Unit tests in `route` module.

## Documentation Updates

Promote FEAT/TASK-015; CHANGELOG.

## Definition of Done

- [x] Code / Tests / Docs / CHANGELOG / gates
