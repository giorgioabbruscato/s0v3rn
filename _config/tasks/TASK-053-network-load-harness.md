# TASK-053: Sprint 8 Task 8.1 — Network load test harness

**ID:** TASK-053  
**Feature:** FEAT-053  
**Sprint:** Sprint 8  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Deliver a multi-peer sustained load harness with p50/p95 latency and swarm failure scenarios, producing a baseline report for post-M6 capacity validation.

## Acceptance Criteria

- [x] Harness beyond FEAT-018 unit/integration coverage (multi-peer, sustained load)
- [x] Measure latency p50/p95 under 3-hop routing load
- [x] Swarm failure / reassignment scenarios scripted and recorded
- [x] Baseline report linked from verify notes
- [x] No PII in load artifacts
- [x] FEAT/TASK-053 Status Done when complete; CHANGELOG cites FEAT-053

## Scope

**In:** load harness, scripts, baseline report  
**Out:** acquiring 1,000 users; cloud prod attack testing; Sprint 7 FEAT-044–052 rework

## Files and Crates

`crates/sovereign-network/src/load_harness.rs`, `tests/load_baseline.rs`, `scripts/network_load_harness.sh`, `stages/03_verify/output/network-load-baseline.md`

## Implementation Notes

Extends `TestNetwork` (FEAT-018). Nearest-rank percentiles. Swarm epoch bump proves reassignment after `fail_nodes(3)`.

## Test Plan

- `cargo test -p sovereign-network load_harness`
- `./scripts/network_load_harness.sh`
- Gates: architecture + documentation scripts

## Documentation Updates

- Roadmap Task 8.1 boxes checked
- CHANGELOG Unreleased → FEAT-053
- Questionnaire → FEAT-054

## Definition of Done

- [x] Code + tests
- [x] Baseline report
- [x] Docs complete; gates pass
- [x] CHANGELOG Unreleased cites FEAT-053
