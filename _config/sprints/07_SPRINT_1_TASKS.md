# Sprint 1: Cryptographic Core Foundation

**Duration:** 4 weeks  
**Phase:** 1 (Identity & Trust)  
**Goal:** Working key generation, storage, and recovery

## Week 1-2: Key Generation

### Task 1.1: Ed25519 Key Pair Generation
- [ ] Create Rust crate `sovereignchat-crypto`
- [ ] Implement Ed25519 key generation (libsodium)
- [ ] Implement X25519 key generation for key exchange
- [ ] Add Base58Check encoding for public ID
- [ ] Add `Sov_` prefix to public ID
- [ ] Write unit tests (100% coverage)

**Acceptance Criteria:**
```rust
let identity = Identity::generate();
assert_eq!(identity.public_id.starts_with("Sov_"), true);
assert_eq!(identity.public_id.len(), 45-55);
```

### Task 1.2: Secure Key Storage
- [ ] Implement key encryption with master key
- [ ] iOS: Integrate with Keychain
- [ ] Android: Integrate with Keystore
- [ ] Desktop: Integrate with OS keychain
- [ ] Add biometric authentication wrapper
- [ ] Write integration tests

**Acceptance Criteria:**
- Keys inaccessible without biometric/PIN
- Keys survive app restart
- Keys wiped on factory reset

## Week 3: Recovery System

### Task 1.3: BIP-39 Seed Phrase
- [ ] Integrate BIP-39 library
- [ ] Generate 12/24 word mnemonic from private key
- [ ] Implement mnemonic → private key derivation
- [ ] Add checksum validation
- [ ] Create UI mockup for seed display

**Acceptance Criteria:**
```rust
let seed = identity.to_mnemonic(24);
let recovered = Identity::from_mnemonic(&seed)?;
assert_eq!(identity.public_id, recovered.public_id);
```

### Task 1.4: Shamir Secret Sharing
- [ ] Integrate Shamir library
- [ ] Split private key into N=5 shares
- [ ] Require K=3 shares for reconstruction
- [ ] Encrypt each share with guardian's public key
- [ ] Implement async recovery vault (24h TTL)

**Acceptance Criteria:**
- 2 shares → reconstruction fails
- 3 shares → reconstruction succeeds
- Shares useless without guardian decryption

## Week 4: Testing & Documentation

### Task 1.5: Unit + Integration Tests
- [ ] 100% unit test coverage for crypto
- [ ] Integration tests for recovery flow
- [ ] Performance benchmarks (key gen <2s)
- [ ] Security tests (side-channel resistance)

### Task 1.6: Documentation
- [ ] API documentation (rustdoc)
- [ ] Usage examples
- [ ] Security considerations document
- [ ] FFI bindings documentation (for Flutter)

## Deliverables

| Item | Location | Format |
|------|----------|--------|
| Crypto Crate | `core/crypto/` | Rust |
| Key Storage | `core/storage/` | Rust + FFI |
| Recovery Module | `core/recovery/` | Rust |
| Tests | `tests/crypto/` | Rust |
| Documentation | `_config/features/` (crypto FEAT docs) | Markdown |

## Definition of Done

- [ ] All tests passing
- [ ] Code reviewed by security engineer
- [ ] No clippy warnings
- [ ] Documentation complete
- [ ] Demo: Generate key, backup, recover on fresh install

## Blockers

- None expected (standard crypto libraries available)

## Dependencies

- `sodiumoxide` or `oregon-trail` (libsodium)
- `bip39` (mnemonic)
- `ssss` or `shamir-secret-sharing` (Shamir)
- Flutter FFI (for mobile integration)