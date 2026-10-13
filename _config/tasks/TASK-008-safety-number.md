# TASK-008: Implement HMAC-SHA512 safety number (6 emoji + 4 digits)

**ID:** TASK-008  
**Feature:** FEAT-008  
**Sprint:** Sprint 2  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Deliver Sprint 2 Task 2.1: a deterministic pairwise safety number API in `sovereign-crypto` using HMAC-SHA512 over canonically ordered Ed25519 verifying keys, mapping into a fixed 2048-emoji dictionary (6 symbols) plus a 4-digit checksum.

## Acceptance Criteria

- [x] `SafetyNumber::generate(pk_a, pk_b)` returns exactly 6 emoji strings and a 4-character digit checksum
- [x] `generate(A, B) == generate(B, A)` for all valid inputs
- [x] Same inputs always produce the same output (deterministic)
- [x] Invalid key lengths return `CryptoError::InvalidParameter`
- [x] Embedded dictionary has exactly 2048 unique entries
- [x] `cargo test --workspace` green; `sovereign-crypto` tarpaulin remains 100%; architecture and documentation scripts pass

## Scope

**In**

- `crates/sovereign-crypto/src/safety.rs` (+ dictionary resource)
- Public re-exports and rustdoc
- FEAT-008 / TASK-008 docs and CHANGELOG

**Out**

- Flutter verification UI / QR / video (Task 2.2+)
- TOFU contact state persistence
- PoW / anti-spam (Task 2.3+)

## Files and Crates

`crates/sovereign-crypto/src/safety.rs`, `crates/sovereign-crypto/src/emoji_dictionary.txt`, `crates/sovereign-crypto/src/lib.rs`, workspace `hmac` dependency, `_config/features/FEAT-008-*.md`, `_config/tasks/TASK-008-*.md`, `CHANGELOG.md`

## Implementation Notes

1. TDD: write failing unit tests for determinism, order-independence, lengths, and bad lengths first.
2. HMAC key = ASCII `SovereignChat_v3`; message = `min(pk_a,pk_b) || max(pk_a,pk_b)` (32||32 bytes).
3. Map MAC bytes: six packed 11-bit indices into the dictionary; next bytes form `u32 % 10000` zero-padded digits.
4. Keep dictionary load as `include_str!` parsed once via `OnceLock` or const-friendly static slice.

## Test Plan

Red-Green: unit tests in `safety` module; run `cargo test -p sovereign-crypto`; run `scripts/check_coverage.sh`.

## Documentation Updates

Promote FEAT-008 and TASK-008; CHANGELOG Unreleased cites FEAT-008 / TASK-008; amend implement-notes and questionnaire.

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
