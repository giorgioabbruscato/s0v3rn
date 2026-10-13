# TASK-009: Implement SHA-256 PoW engine and difficulty formula

**ID:** TASK-009  
**Feature:** FEAT-009  
**Sprint:** Sprint 2  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Deliver Sprint 2 Task 2.3: a SHA-256 proof-of-work solver/verifier and Phase 1 difficulty calculation (device benchmark, reputation, trust) inside `sovereign-crypto`, with difficulties clamped to 100..=50000.

## Acceptance Criteria

- [x] `calculate_pow_difficulty` returns values in `100..=50000` for valid positive inputs
- [x] `PowSolution::solve` + `verify` round-trip succeeds at low difficulty
- [x] Invalid / non-finite factors or empty challenge return `CryptoError::InvalidParameter`
- [x] Device benchmark helper returns a positive hashes-per-second estimate
- [x] `cargo test --workspace` green; crypto tarpaulin 100%; architecture + documentation scripts pass

## Scope

**In**

- `crates/sovereign-crypto/src/pow.rs` and public re-exports
- FEAT-009 / TASK-009 docs and CHANGELOG

**Out**

- Rate limiting / behavioral analysis (Task 2.4)
- Message-send integration (Task 2.6)
- Flutter UI

## Files and Crates

`crates/sovereign-crypto/src/pow.rs`, `crates/sovereign-crypto/src/lib.rs`, `_config/features/FEAT-009-*.md`, `_config/tasks/TASK-009-*.md`, `CHANGELOG.md`

## Implementation Notes

1. TDD first: difficulty clamp tests, then solve/verify at difficulty 100.
2. Target interpretation: treat difficulty `d` as expected work units; accept a digest when the first 8 bytes as big-endian `u64` are `< u64::MAX / d` (simple, fast to test). Document this mapping in rustdoc.
3. Keep solve loop interruptible only by completion; no async runtime required.

## Test Plan

Unit tests in `pow` module; coverage via `scripts/check_coverage.sh`.

## Documentation Updates

Promote FEAT-009 / TASK-009; CHANGELOG Unreleased; implement-notes + questionnaire.

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
