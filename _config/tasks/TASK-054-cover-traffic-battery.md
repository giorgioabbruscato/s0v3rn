# TASK-054: Sprint 8 Task 8.2 — Cover-traffic battery profiling

**ID:** TASK-054  
**Feature:** FEAT-054  
**Sprint:** Sprint 8  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Profile cover-traffic modes on Android + iOS, document drain vs privacy tradeoffs, and set or document recommended beta defaults—without PII in artifacts.

## Acceptance Criteria

- [ ] Profile cover-traffic modes on real Android + iOS devices (or farm)
- [ ] Document drain vs. privacy mode tradeoffs
- [ ] Tune defaults or document recommended modes for beta
- [ ] No PII in profiling artifacts
- [ ] FEAT/TASK-054 Status Done when complete; CHANGELOG cites FEAT-054

## Scope

**In:** profiling methodology, device/farm runs, docs/defaults  
**Out:** redesign of onion cover crypto; cloud prod load; FEAT-053 rework

## Files and Crates

`crates/sovereign-network/src/cover.rs`, `mobile/`, scripts, verify-notes

## Implementation Notes

Promote with Sprint 8 Task 8.2. Soft-gap host without devices like FEAT-044/051 pattern.

## Test Plan

- Cover unit gates still pass
- Device profile evidence or documented waiver with issues

## Documentation Updates

- Roadmap Task 8.2 links to FEAT/TASK-054
- CHANGELOG on implementation

## Definition of Done

- [ ] Profiling evidence or explicit soft-gap waiver
- [ ] Docs complete; gates pass
- [ ] CHANGELOG Unreleased cites FEAT-054
