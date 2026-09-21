# Implementation notes (Sprint 1 continuation)

## Delivered

- ADR-001, FEAT/TASK 003–005 promoted
- `sovereign-crypto`: HKDF master entropy, seal/PIN, BIP-39, Shamir N=5/K=3, guardian AEAD, recovery vault
- `sovereign-storage`: `IdentityKeyStore`, `MemoryIdentityStore`, `OsKeyringStore` (hex password in OS keychain)

## Coverage

- `sovereign-crypto`: 100% (tarpaulin `--packages sovereign-crypto`)
- `sovereign-storage`: ≥80% (91.3% measured; a few OS keyring error arms remain)

## Open follow-ups

- Flutter iOS Keychain / Android Keystore FFI backends for `IdentityKeyStore`
- Network guardian protocol / server vault
- Sprint 1.5–1.6 benchmarks and FFI docs
