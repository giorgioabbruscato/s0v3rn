# TASK-053: Sprint 8 Task 8.1 — Network load test harness

**ID:** TASK-053  
**Feature:** FEAT-053  
**Sprint:** Sprint 8  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Deliver a multi-peer sustained load harness with p50/p95 latency and swarm failure scenarios, producing a baseline report for post-M6 capacity validation.

## Acceptance Criteria

- [ ] Harness beyond FEAT-018 unit/integration coverage (multi-peer, sustained load)
- [ ] Measure latency p50/p95 under 3-hop routing load
- [ ] Swarm failure / reassignment scenarios scripted and recorded
- [ ] Baseline report linked from verify notes
- [ ] No PII in load artifacts
- [ ] FEAT/TASK-053 Status Done when complete; CHANGELOG cites FEAT-053

## Scope

**In:** load harness, scripts, baseline report  
**Out:** acquiring 1,000 users; cloud prod attack testing; Sprint 7 FEAT-044–052 rework

## Files and Crates

`crates/sovereign-network/`, `tests/`, scripts, `stages/03_verify/output/`

## Implementation Notes

Promote at Sprint 8 start (Sprint 7 closed). Prefer compose/local peers.

## Test Plan

- Sustained multi-peer run
- Failure injection + recovery metrics
- Gates: architecture + documentation scripts

## Documentation Updates

- Roadmap Task 8.1 links to FEAT/TASK-053
- CHANGELOG on implementation

## Definition of Done

- [ ] Code + tests
- [ ] Baseline report
- [ ] Docs complete; gates pass
- [ ] CHANGELOG Unreleased cites FEAT-053
