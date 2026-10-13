# TASK-020: Sprint 4 Task 4.1

**ID:** TASK-020  
**Feature:** FEAT-020  
**Sprint:** Sprint 4  
**Status:** Done  

## Goal

Implement Sprint 4 Task 4.1: Pre-key pool generation, replenishment, and swarm directory upload/download.

## Acceptance Criteria

- [x] Task 4.1 acceptance from sprint doc met in tests
- [x] Docs promoted (FEAT/TASK-020)
- [x] CHANGELOG Unreleased cites FEAT-020
- [x] Gates + crypto coverage 100% where crypto touched

## Scope

**In:** crates/sovereign-crypto/src/prekey.rs, crates/sovereign-network/src/prekey_dir.rs  
**Out:** Live multi-device sync UI; external formal audit (soft gap)

## Files and Crates

crates/sovereign-crypto/src/prekey.rs, crates/sovereign-network/src/prekey_dir.rs

## Implementation Notes

PreKeyBundle::generate (100 OPK / 3 SPK), replenish below 20, PreKeyDirectory upload/download/consume_opk.

## Test Plan

Automated tests for Task 4.1; soft gaps: no Android/Xcode, no external security engineer sign-off.

## Documentation Updates

Promote FEAT/TASK-020; update questionnaire.

## Definition of Done

- [x] Code / Tests / Docs / CHANGELOG / gates
