# Sprint 4: X3DH Key Exchange & Session Management

**Duration:** 4 weeks  
**Phase:** 3 (Cryptography Protocol)  
**Goal:** Working E2EE session establishment with forward secrecy

## Week 1-2: X3DH Implementation

### Task 4.1: Pre-Key Management
- [x] Implement pre-key generation (OPK + SPK + IK)
- [x] Create pre-key pool (100 OPK, 3 SPK)
- [x] Implement automatic replenishment (when OPK <20)
- [x] Add pre-key upload to swarm API
- [x] Implement pre-key download with verification

**Acceptance Criteria:**
```rust
let prekeys = PreKeyBundle::generate(&identity, 100, 3);
assert_eq!(prekeys.one_time_keys.len(), 100);
assert_eq!(prekeys.signed_pre_keys.len(), 3);
// SPK signed with Identity Key
```

### Task 4.2: X3DH Key Exchange Protocol
- [x] Implement full X3DH handshake
- [x] Compute shared secret: DH(IK_A, SPK_B) + DH(EK_A, IK_B) + DH(EK_A, SPK_B) + DH(EK_A, OPK_B)
- [x] Derive session key with HKDF-SHA512
- [x] Mark OPK as used, notify swarm for deletion
- [x] Handle fallback to SPK when OPK exhausted

**Acceptance Criteria:**
```rust
let session = X3DH::initiate(&alice_identity, &bob_prekeys)?;
assert_eq!(alice_session.shared_secret, bob_session.shared_secret);
// Forward secrecy: OPK used only once
```

### Task 4.3: Pre-Key Verification
- [x] Verify SPK signature with IK_B
- [x] Check OPK not used before (local counter)
- [x] Detect and reject MITM attempts
- [x] Show user warning on verification failure
- [x] Log all verification failures for audit

**Acceptance Criteria:**
- MITM attack detected and blocked
- Verification completes in <500ms
- Clear user-facing error messages

## Week 3: Double Ratchet

### Task 4.4: Ratchet State Management
- [x] Implement root key derivation
- [x] Implement sending chain key ratchet
- [x] Implement receiving chain key ratchet
- [x] Add message counter tracking
- [x] Encrypt ratchet state for local storage

**Acceptance Criteria:**
```rust
let mut session = Session::new(shared_secret);
let message_key = session.ratchet_send();
// Each call advances the ratchet
// Previous keys cannot be derived
```

### Task 4.5: Message Encryption/Decryption
- [ ] Encrypt message with AES-256-GCM
- [ ] Include message key index in header
- [ ] Decrypt and verify MAC on receive
- [ ] Handle out-of-order messages (buffer)
- [ ] Implement message key caching (for reordering)

**Acceptance Criteria:**
- Message encryption <50ms
- Decryption verifies integrity
- Out-of-order messages handled (up to 1000 gap)

### Task 4.6: Session Resync Protocol
- [ ] Detect desynchronization (gap >100 messages)
- [ ] Request resync from sender
- [ ] Reconstruct chain from previous root key
- [ ] Fallback to new X3DH if resync fails
- [ ] Notify user only on full reset

**Acceptance Criteria:**
- Resync succeeds for gaps <1000 messages
- User notified only when necessary
- No message loss during resync

## Week 4: Integration & Testing

### Task 4.7: End-to-End Session Flow
- [ ] Connect X3DH → Double Ratchet → Message send
- [ ] Test session establishment between 2 clients
- [ ] Verify forward secrecy (compromise current key, past safe)
- [ ] Verify post-compromise security (self-healing)
- [ ] Test with network interruptions

**Acceptance Criteria:**
- Session established in <1 second
- 1000 messages exchanged without error
- Forward secrecy verified (cryptographic test)
- Post-compromise security verified

### Task 4.8: Security Testing
- [ ] Fuzz test X3DH implementation
- [ ] Side-channel resistance testing
- [ ] Timing attack analysis
- [ ] Memory safety audit (valgrind/sanitizer)
- [ ] External review (security engineer)

**Acceptance Criteria:**
- No memory leaks detected
- No timing vulnerabilities
- No side-channel leaks
- All fuzz tests pass (1M+ iterations)

## Deliverables

| Item | Location | Format |
|------|----------|--------|
| X3DH Implementation | `core/crypto/x3dh.rs` | Rust |
| Pre-Key Manager | `core/crypto/prekeys.rs` | Rust |
| Double Ratchet | `core/crypto/ratchet.rs` | Rust |
| Session Storage | `core/crypto/session_store.rs` | Rust |
| Message Cipher | `core/crypto/message_cipher.rs` | Rust |
| Tests | `tests/crypto/sessions/` | Rust |
| Security Report | `stages/03_verify/output/sprint4_audit.md` | Markdown |

## Definition of Done

- [ ] X3DH handshake completes successfully
- [ ] Double Ratchet advances every message
- [ ] Forward secrecy cryptographically verified
- [ ] Post-compromise security verified
- [ ] All security tests passing
- [ ] Code audited by security engineer
- [ ] Demo: Two clients exchange 100+ E2EE messages

## Blockers

- None expected (Signal Protocol well-documented)
- Potential issue: Pre-key synchronization across multi-device

## Dependencies

- Sprint 1-3 completion
- `curve25519-dalek` (elliptic curves)
- `hkdf` (key derivation)
- `aes-gcm` (symmetric encryption)
- `chacha20poly1305` (alternative cipher)