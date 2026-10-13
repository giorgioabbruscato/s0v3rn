# TASK-007: Sprint 1.6 rustdoc examples, security doc, and FFI contract

**ID:** TASK-007  
**Feature:** FEAT-007  
**Sprint:** Sprint 1  
**Status:** Done  

## Goal

Close Sprint 1 Task 1.6 by ensuring rustdoc usage examples cover the main identity lifecycle, publishing a crypto security considerations document, and documenting the Flutter FFI contract for identity APIs—without creating empty mobile stubs.

## Acceptance Criteria

- [x] `sovereign-crypto` crate-level rustdoc includes a short end-to-end usage example (generate → seal → mnemonic note → Shamir overview)
- [x] `_config/crypto-security.md` covers threat notes, what must never be logged, KDF/AEAD/Shamir/vault defaults, and audit boundaries
- [x] `_config/ffi-flutter-identity.md` lists planned FFI functions, ownership rules (crypto in Rust only), error mapping, and deferred Keychain/Keystore backends
- [x] FEAT-007 / TASK-007 promoted; CHANGELOG Unreleased cites FEAT-007 / TASK-007
- [x] `python3 scripts/check_documentation.py` and `validate_architecture.py` pass; `cargo test --workspace` remains green

## Scope

**In**

- Rustdoc polish on `crates/sovereign-crypto/src/lib.rs` (and minimal public API gaps if any)
- `_config/crypto-security.md`, `_config/ffi-flutter-identity.md`
- FEAT-007 / TASK-007 markdown and CHANGELOG

**Out**

- Creating `mobile/` or Dart packages
- Implementing iOS/Android keystore plugins
- Network/server protocol docs beyond pointing to later sprints

## Files and Crates

`crates/sovereign-crypto/src/lib.rs`, `_config/crypto-security.md`, `_config/ffi-flutter-identity.md`, `_config/features/FEAT-007-*.md`, `_config/tasks/TASK-007-*.md`, `CHANGELOG.md`

## Implementation Notes

1. Prefer documenting existing APIs over inventing new ones.
2. FFI doc must say Dart must not use `pointycastle` / similar (matches architecture validator).
3. Link FEAT-007 Related Documents to the new `_config/` files.

## Test Plan

No new product logic expected. Re-run `cargo test --workspace` and doc gates after rustdoc edits (doctests must pass).

## Documentation Updates

Promote FEAT-007 and TASK-007; add Unreleased CHANGELOG bullets; keep FEAT-003 out-of-scope note consistent with deferred mobile keystore.

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
