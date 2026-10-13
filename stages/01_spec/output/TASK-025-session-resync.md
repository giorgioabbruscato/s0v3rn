# TASK-025: Sprint 4 Task 4.6

**ID:** TASK-025  
**Feature:** FEAT-025  
**Sprint:** Sprint 4  
**Status:** Done  

## Goal

Implement Sprint 4 Task 4.6: Soft resync for gaps and hard fail beyond MAX_SKIP.

## Acceptance Criteria

- [x] Task 4.6 acceptance from sprint doc met in tests
- [x] Docs promoted (FEAT/TASK-025)
- [x] CHANGELOG Unreleased cites FEAT-025
- [x] Gates + crypto coverage 100% where crypto touched

## Scope

**In:** crates/sovereign-crypto/src/ratchet.rs  
**Out:** Live multi-device sync UI; external formal audit (soft gap)

## Files and Crates

crates/sovereign-crypto/src/ratchet.rs

## Implementation Notes

try_resync; gap>100 soft skip; gap>1000 SessionFailed.

## Test Plan

Automated tests for Task 4.6; soft gaps: no Android/Xcode, no external security engineer sign-off.

## Documentation Updates

Promote FEAT/TASK-025; update questionnaire.

## Definition of Done

- [x] Code / Tests / Docs / CHANGELOG / gates
