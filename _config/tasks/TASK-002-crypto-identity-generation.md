# TASK-002: Workspace skeleton and Ed25519/X25519 identity generation

**ID:** TASK-002  
**Feature:** FEAT-002  
**Sprint:** Sprint 1  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Create the Cargo workspace with `sovereign-crypto` and implement `Identity::generate()` producing Ed25519 + X25519 keys and a `Sov_` + Base58Check public ID, matching Sprint 1 Task 1.1 under the canonical crate layout.

## Acceptance Criteria

- [x] Root `Cargo.toml` workspace includes `crates/sovereign-crypto`
- [x] `Identity::generate()` returns a typed `Result` and succeeds with OS CSPRNG
- [x] `public_id()` starts with `Sov_` and length is in `45..=55`
- [x] X25519 public key is available on the identity for later key exchange
- [x] Private key material is zeroized on drop and omitted from `Debug`
- [x] Unit tests cover prefix, length, uniqueness, and Base58Check payload match
- [x] `sovereign-crypto` does not depend on server/UI crates
- [x] `python3 scripts/validate_architecture.py` and `check_documentation.py` pass
- [x] `cargo test -p sovereign-crypto` passes

## Scope

**In**

- Cargo workspace + `crates/sovereign-crypto` library
- Ed25519 and X25519 generation, public ID encoding, typed errors, rustdoc, unit tests
- Living docs FEAT-002 / TASK-002 and CHANGELOG Unreleased line

**Out**

- OS keychain / Keystore persistence (Sprint 1 Task 1.2)
- BIP-39 and Shamir recovery (Tasks 1.3–1.4)
- FFI/WASM bindings, Flutter/Tauri UI
- Other workspace crates (`sovereign-network`, etc.) beyond optional empty stubs if needed later

## Files and Crates

- `Cargo.toml` (workspace)
- `crates/sovereign-crypto/Cargo.toml`
- `crates/sovereign-crypto/src/lib.rs` and modules (`identity`, `error`, `public_id`)
- `_config/features/FEAT-002-cryptographic-identity.md`
- `_config/tasks/TASK-002-crypto-identity-generation.md`
- `CHANGELOG.md`
- `.gitignore` for Rust artifacts

## Implementation Notes

1. Prefer promoted docs in `_config/` over draft-only paths.
2. TDD: write failing tests for `Identity::generate` invariants first.
3. Use `ed25519-dalek` + `x25519-dalek` + `bs58` with checksum; do not use non-crypto `rand` for keys.
4. Follow `_config/architecture.md` names (`sovereign-crypto`, not `sovereignchat-crypto` / `core/crypto/`).
5. Library errors via `thiserror`; no secret leakage in `Display`.

## Test Plan

1. Red: tests asserting `Sov_` prefix, length `45..=55`, distinct IDs, Debug redaction.
2. Green: minimal `Identity::generate` implementation.
3. Refactor: split encoding/error modules under Clean Code limits (<50 lines/fn, ≤3 params).
4. Run `cargo test -p sovereign-crypto` and documentation/architecture scripts.

## Documentation Updates

- Promote FEAT-002 and TASK-002 into `_config/`
- `CHANGELOG.md` Unreleased cites FEAT-002 / TASK-002
- Public APIs documented with `///` (examples, errors, security)

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
