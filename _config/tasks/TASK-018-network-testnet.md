# TASK-018: Network testing harness (10 nodes, failures, load)

**ID:** TASK-018  
**Feature:** FEAT-018  
**Sprint:** Sprint 3  
**Status:** Done  

## Goal

Deliver Sprint 3 Task 3.5 automated network tests.

## Acceptance Criteria

- [x] 10-node test network
- [x] E2E latency measured (<2s assert)
- [x] Survives 3 node failures via reroute
- [x] Load test 1000 stored messages
- [x] RSS sampling helper present
- [x] Gates + CHANGELOG

## Scope

**In:** `testnet.rs`  
**Out:** Docker Compose external testnet (optional later)

## Files and Crates

`crates/sovereign-network/src/testnet.rs`, FEAT/TASK-018, CHANGELOG

## Implementation Notes

In-process simulation only.

## Test Plan

Unit tests in `testnet`.

## Documentation Updates

Promote FEAT/TASK-018.

## Definition of Done

- [x] Code / Tests / Docs / CHANGELOG / gates
