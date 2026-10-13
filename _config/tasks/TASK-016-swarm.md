# TASK-016: Swarm management RS(7,4)

**ID:** TASK-016  
**Feature:** FEAT-016  
**Sprint:** Sprint 3  
**Status:** Done  

## Goal

Implement Sprint 3 Task 3.3 swarm assignment and Reed-Solomon encoding.

## Acceptance Criteria

- [x] Swarm has 7 nodes
- [x] RS(7,4) recovers with any 4 shards
- [x] Epoch rotation changes membership
- [x] Gates + CHANGELOG

## Scope

**In:** `swarm.rs`  
**Out:** Network transport for shard storage (Task 3.4)

## Files and Crates

`crates/sovereign-network/src/swarm.rs`, FEAT/TASK-016, CHANGELOG

## Implementation Notes

`reed-solomon-erasure` galois_8.

## Test Plan

Unit tests.

## Documentation Updates

Promote FEAT/TASK-016.

## Definition of Done

- [x] Code / Tests / Docs / CHANGELOG / gates
