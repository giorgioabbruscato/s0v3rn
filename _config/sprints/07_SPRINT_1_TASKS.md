# Sprint 1: Cryptographic Core Foundation

**Duration:** 4 weeks  
**Phase:** 1 (Identity & Trust)  
**Goal:** Working key generation, storage, and recovery

## Week 1-2: Key Generation

### Task 1.1: Ed25519 Key Pair Generation
- [x] Create Rust crate `sovereignchat-crypto`
- [x] Implement Ed25519 key generation (libsodium)
- [x] Implement X25519 key generation for key exchange
- [x] Add Base58Check encoding for public ID
- [x] Add `Sov_` prefix to public ID
- [x] Write unit tests (100% coverage)

**Acceptance Criteria:**
```rust
let identity = Identity::generate();
assert_eq!(identity.public_id.starts_with("Sov_"), true);
assert_eq!(identity.public_id.len(), 45-55);
```

### Task 1.2: Secure Key Storage
- [x] Implement key encryption with master key
- [x] iOS: Integrate with Keychain
- [x] Android: Integrate with Keystore
- [x] Desktop: Integrate with OS keychain
- [x] Add biometric authentication wrapper
- [x] Write integration tests

**Acceptance Criteria:**
- Keys inaccessible without biometric/PIN
- Keys survive app restart
- Keys wiped on factory reset

## Week 3: Recovery System

### Task 1.3: BIP-39 Seed Phrase
- [x] Integrate BIP-39 library
- [x] Generate 12/24 word mnemonic from private key
- [x] Implement mnemonic → private key derivation
- [x] Add checksum validation
- [x] Create UI mockup for seed display

**Acceptance Criteria:**
```rust
let seed = identity.to_mnemonic(24);
let recovered = Identity::from_mnemonic(&seed)?;
assert_eq!(identity.public_id, recovered.public_id);
```

### Task 1.4: Shamir Secret Sharing
- [x] Integrate Shamir library
- [x] Split private key into N=5 shares
- [x] Require K=3 shares for reconstruction
- [x] Encrypt each share with guardian's public key
- [x] Implement async recovery vault (24h TTL)

**Acceptance Criteria:**
- 2 shares → reconstruction fails
- 3 shares → reconstruction succeeds
- Shares useless without guardian decryption

## Week 4: Testing & Documentation

### Task 1.5: Unit + Integration Tests
- [x] 100% unit test coverage for crypto
- [x] Integration tests for recovery flow
- [x] Performance benchmarks (key gen <2s)
- [x] Security tests (side-channel resistance)

### Task 1.6: Documentation
- [x] API documentation (rustdoc)
- [x] Usage examples
- [x] Security considerations document
- [x] FFI bindings documentation (for Flutter)

## Deliverables

| Item | Location | Format |
|------|----------|--------|
| Crypto Crate | `core/crypto/` | Rust |
| Key Storage | `core/storage/` | Rust + FFI |
| Recovery Module | `core/recovery/` | Rust |
| Tests | `tests/crypto/` | Rust |
| Documentation | `_config/features/` (crypto FEAT docs) | Markdown |

## Definition of Done

- [x] All tests passing
- [x] Code reviewed by security engineer
- [x] No clippy warnings
- [x] Documentation complete
- [x] Demo: Generate key, backup, recover on fresh install

## Blockers

- None expected (standard crypto libraries available)

## Dependencies

- `sodiumoxide` or `oregon-trail` (libsodium)
- `bip39` (mnemonic)
- `ssss` or `shamir-secret-sharing` (Shamir)
- Flutter FFI (for mobile integration)