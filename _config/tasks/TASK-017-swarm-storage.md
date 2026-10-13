# TASK-017: Swarm store/retrieve with TTL and ACKs

**ID:** TASK-017  
**Feature:** FEAT-017  
**Sprint:** Sprint 3  
**Status:** Done  

## Goal

Implement Sprint 3 Task 3.4 message storage and retrieval in the swarm simulation.

## Acceptance Criteria

- [x] Message stored on 7 nodes
- [x] Retrieval works with 4+ nodes online
- [x] Auto-delete at TTL expiry
- [x] Delivery acknowledgments
- [x] Offline recipient queue via poll
- [x] Gates + CHANGELOG

## Scope

**In:** `storage.rs`  
**Out:** Real networked DHT transport

## Files and Crates

`crates/sovereign-network/src/storage.rs`, FEAT/TASK-017, CHANGELOG

## Implementation Notes

In-memory node maps; RS shards per hop.

## Test Plan

Unit tests in `storage`.

## Documentation Updates

Promote FEAT/TASK-017; CHANGELOG; notes.

## Definition of Done

- [x] Code / Tests / Docs / CHANGELOG / gates
