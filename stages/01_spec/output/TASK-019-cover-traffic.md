# TASK-019: Cover traffic foundation

**ID:** TASK-019  
**Feature:** FEAT-019  
**Sprint:** Sprint 3  
**Status:** Done  

## Goal

Implement Sprint 3 Task 3.6 cover traffic policy and onion-sized cover blobs.

## Acceptance Criteria

- [x] Cover blobs same size as onion (indistinguishable length)
- [x] Battery impact constants Max/Balanced/Power
- [x] Auto-disable below 20% battery
- [x] Wi-Fi-only option
- [x] Gates + CHANGELOG

## Scope

**In:** `cover.rs`  
**Out:** Live radio scheduling on device

## Files and Crates

`crates/sovereign-network/src/cover.rs`, FEAT/TASK-019, CHANGELOG

## Implementation Notes

Deterministic pad pattern for tests.

## Test Plan

Unit tests in `cover`.

## Documentation Updates

Promote FEAT/TASK-019.

## Definition of Done

- [x] Code / Tests / Docs / CHANGELOG / gates
