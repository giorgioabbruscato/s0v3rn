# TASK-006: Sprint 1.5 integration, performance, and security tests

**ID:** TASK-006  
**Feature:** FEAT-006  
**Sprint:** Sprint 1  
**Status:** Done  

## Goal

Close Sprint 1 Task 1.5 by adding integration tests for the recovery and seal-persist flows, a key-generation performance assertion (<2s), and automated secret non-leakage / Debug-redaction checks—without inventing new product APIs.

## Acceptance Criteria

- [x] Integration test: generate → 24-word mnemonic round-trip preserves `public_id`
- [x] Integration test: N=5/K=3 split → seal shares to guardians → open with guardian secrets → vault deposit → recover same `public_id`; two shares alone fail
- [x] Integration test: seal_with_pin → `MemoryIdentityStore` save/load → unseal_with_pin restores identity
- [x] Performance: `Identity::generate` completes in under 2 seconds (asserted in a test)
- [x] Security: `CryptoError` `Display`/`Debug` and `Identity`/`RecoveryShare` `Debug` never include a planted mnemonic/PIN/share hex substring
- [x] `cargo test --workspace` green; crypto tarpaulin remains 100%; architecture and documentation scripts pass

## Scope

**In**

- `crates/sovereign-crypto/tests/*.rs` integration + security + performance tests
- `crates/sovereign-storage/tests/*.rs` seal-persist integration test
- FEAT-006 / TASK-006 docs and CHANGELOG

**Out**

- Formal side-channel lab measurements
- Criterion/harness bench crate (wall-clock test assert is enough for Sprint 1.5)
- Flutter / mobile FFI implementation (see FEAT-007 docs only)
- Network guardian protocol / server vault

## Files and Crates

`crates/sovereign-crypto/tests/`, `crates/sovereign-storage/tests/`, `_config/features/FEAT-006-*.md`, `_config/tasks/TASK-006-*.md`, `CHANGELOG.md`

## Implementation Notes

1. Prefer TDD: write failing integration tests first, then confirm existing APIs already satisfy them (minimal or no production code changes).
2. Use `MemoryIdentityStore` only for persistence integration (OS keyring remains unit-tested in-crate).
3. Do not log secrets in test output (`assert!` comparisons only).

## Test Plan

Red-Green: add integration/security/perf tests; run `cargo test --workspace`; run tarpaulin packages as in `scripts/check_coverage.sh`.

## Documentation Updates

Promote FEAT-006 and TASK-006; CHANGELOG Unreleased cites FEAT-006 / TASK-006; amend Sprint 1 notes in `stages/02_implement/output/implement-notes.md` if present.

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
