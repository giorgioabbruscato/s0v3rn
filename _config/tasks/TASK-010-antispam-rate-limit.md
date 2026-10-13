# TASK-010: Stranger rate limiter, spam reports, behavioral fingerprint

**ID:** TASK-010  
**Feature:** FEAT-010  
**Sprint:** Sprint 2  
**Status:** Done  

## Goal

Deliver Sprint 2 Task 2.4 core client logic: sliding-window stranger send accounting with progressive delay after 50/hour, spam-report book with 5→10× difficulty multiplier, and a basic SHA-256 behavioral fingerprint helper.

## Acceptance Criteria

- [x] ≤50 stranger sends in one hour → zero progressive delay
- [x] >50 → non-zero progressive delay, capped at 30s
- [x] Sends older than one hour drop out of the window
- [x] Five unique reporters yield `difficulty_multiplier == 10.0`; fewer yield `1.0`
- [x] Duplicate reporter votes do not increase the count
- [x] Behavioral fingerprint is deterministic for the same features
- [x] `cargo test --workspace` green; crypto tarpaulin 100%; doc/architecture scripts pass

## Scope

**In:** `crates/sovereign-crypto/src/antispam.rs`, docs, CHANGELOG  
**Out:** Flutter UI, server-side report aggregation, message-send wiring (Task 2.6), persistent storage

## Files and Crates

`crates/sovereign-crypto/src/antispam.rs`, `lib.rs`, FEAT-010/TASK-010, CHANGELOG

## Implementation Notes

1. TDD: window/threshold tests first with fake `Instant` offsets via recording timestamps.
2. Store `Vec<Instant>` per opaque peer key (hex or raw bytes keyed by SHA-256 of id to bound key size).
3. Progressive delay formula documented in FEAT-010.

## Test Plan

Unit tests in `antispam` module; coverage gate.

## Documentation Updates

Promote FEAT/TASK-010; CHANGELOG; questionnaire; implement/verify notes.

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] Architecture and documentation scripts pass
