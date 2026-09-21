# FEAT-004: BIP-39 mnemonic recovery

**ID:** FEAT-004  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Users need a paper backup of their identity. Without BIP-39 export/import, losing a device permanently loses the account (Tier 1 recovery in Phase 1).

## Behavior

Happy path: `Identity::to_mnemonic(24)` yields a valid BIP-39 phrase; `Identity::from_mnemonic` restores the same `public_id`. 12-word phrases use 128-bit entropy; 24-word use 256-bit. Invalid checksum or word list → typed error.

Identity generation uses hierarchical HKDF from master entropy (ADR §4.1) so a single mnemonic regenerates Ed25519 and X25519 keys.

## Architecture

All in `sovereign-crypto` (`mnemonic` module + master HKDF). No storage crate required.

## Public APIs / UI Surfaces

```rust
let phrase = identity.to_mnemonic(MnemonicLength::Words24)?;
let restored = Identity::from_mnemonic(&phrase)?;
assert_eq!(identity.public_id(), restored.public_id());
```

UI mockups are out of scope (Rust API only).

## Security and Privacy

Mnemonics are equivalent to the private key—never log or persist in plaintext stores. Zeroize temporary entropy buffers.

## Configuration, Limits, and TTLs

English BIP-39 wordlist only in v1.

## Testing

Round-trip 12 and 24 words; reject corrupted checksum; coverage remains 100% for crypto.

## Related Documents

- ADRs: `_config/architecture-decisions.md` §4.1–4.2; ADR-001 (master entropy)
- Phase / sprint: `_config/sprints/07_SPRINT_1_TASKS.md` Task 1.3; `_config/phases/01_PHASE_1_IDENTITY_TRUST.md`
- Tasks: TASK-004
- Changelog: Unreleased FEAT-004

## How to Operate / Debug

Test only with throwaway identities. If restore mismatches, verify mnemonic whitespace/normalization and word count.
