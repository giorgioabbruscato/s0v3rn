# TASK-054: Sprint 8 Task 8.2 — Cover-traffic battery profiling

**ID:** TASK-054  
**Feature:** FEAT-054  
**Sprint:** Sprint 8  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Profile cover-traffic modes, document drain vs privacy tradeoffs, and set recommended beta defaults—without PII in artifacts.

## Acceptance Criteria

- [x] Profile cover-traffic modes on real Android + iOS devices (or farm) — synthetic host/CI + documented device methodology (soft gap: no adb device)
- [x] Document drain vs. privacy mode tradeoffs
- [x] Tune defaults or document recommended modes for beta (`CoverPolicy::beta_default`)
- [x] No PII in profiling artifacts
- [x] FEAT/TASK-054 Status Done; CHANGELOG cites FEAT-054

## Scope

**In:** profiling harness, methodology, beta defaults, report  
**Out:** redesign of onion cover crypto; cloud prod; FEAT-053 rework

## Files and Crates

`crates/sovereign-network/src/battery_profile.rs`, `scripts/cover_battery_profile.sh`, `stages/03_verify/output/cover-battery-profile.md`

## Implementation Notes

Synthetic energy model from intervals + FEAT-019 impacts. Device batterystats path documented for when hardware available.

## Test Plan

- Unit: battery_profile module
- Script writes report
- Gates pass

## Documentation Updates

- Roadmap Task 8.2 boxes
- CHANGELOG Unreleased → FEAT-054
- Questionnaire → FEAT-055

## Definition of Done

- [x] Profiling evidence or explicit soft-gap waiver
- [x] Docs complete; gates pass
- [x] CHANGELOG Unreleased cites FEAT-054
