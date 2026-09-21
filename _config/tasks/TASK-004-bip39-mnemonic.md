# TASK-004: BIP-39 mnemonic export and restore

**ID:** TASK-004  
**Feature:** FEAT-004  
**Sprint:** Sprint 1  
**Status:** Done  

## Goal

Derive identity keys from master entropy via HKDF and implement BIP-39 12/24-word mnemonic export/restore with checksum validation.

## Acceptance Criteria

- [x] `to_mnemonic` / `from_mnemonic` round-trip preserves `public_id` for 12 and 24 words
- [x] Invalid mnemonic checksum fails with typed error
- [x] `Identity::generate` uses HKDF from CSPRNG master entropy
- [x] No mnemonic or entropy in `Debug`/`Display` of errors
- [x] Crypto tests pass at 100% coverage

## Scope

**In:** HKDF master model, BIP-39 APIs, tests, docs  
**Out:** UI seed display mockup; cloud backup

## Files and Crates

`crates/sovereign-crypto/src/{identity,master,mnemonic}.rs`, FEAT-004, TASK-004, CHANGELOG

## Implementation Notes

Use `bip39` crate; HKDF-SHA256 with domain-separated info labels for Ed25519 and X25519 seeds.

## Test Plan

TDD round-trip and negative checksum tests.

## Documentation Updates

FEAT-004, TASK-004, CHANGELOG, rustdoc; amend FEAT-002 architecture note if needed for HKDF.

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
