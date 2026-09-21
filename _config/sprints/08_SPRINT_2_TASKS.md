# Sprint 2: Identity Verification & Anti-Spam

**Duration:** 4 weeks  
**Phase:** 1 (Identity & Trust)  
**Goal:** Working identity verification and PoW anti-spam

## Week 1-2: Identity Verification

### Task 2.1: Safety Number Generation
- [ ] Implement HMAC-SHA512 safety number algorithm
- [ ] Create 2048-emoji dictionary
- [ ] Generate 6 emoji + 4 digit checksum
- [ ] Ensure identical output on both devices
- [ ] Write collision resistance tests

**Acceptance Criteria:**
```rust
let safety = SafetyNumber::generate(&alice_pub, &bob_pub);
assert_eq!(safety.emoji.len(), 6);
assert_eq!(safety.digits.len(), 4);
// Same inputs = same output on both devices
```

### Task 2.2: Verification UI (Flutter)
- [ ] Create emoji display widget
- [ ] Add checksum display
- [ ] Implement QR code generation/scanning
- [ ] Add verification status indicators (🟢🟡🔴)
- [ ] Create video call integration mockup

**Acceptance Criteria:**
- Emoji clearly visible on small screens
- QR scan completes in <3 seconds
- Status updates in real-time

## Week 3: Proof-of-Work

### Task 2.3: PoW Engine
- [ ] Implement hash-based PoW (SHA-256)
- [ ] Create device benchmark (first launch)
- [ ] Implement difficulty calculation formula
- [ ] Add reputation factor (spam reports)
- [ ] Add trust factor (recipient relationship)

**Acceptance Criteria:**
```rust
let difficulty = calculate_pow_difficulty(
    user_profile,
    device_benchmark,
    recipient_trust
);
assert!(difficulty >= 100 && difficulty <= 50000);
// Completes in 1-2s on reference device
```

### Task 2.4: Rate Limiting & Behavioral Analysis
- [ ] Track messages to strangers per hour
- [ ] Implement progressive delay after 50 messages
- [ ] Add basic behavioral fingerprinting
- [ ] Create spam report mechanism
- [ ] Implement community verification (5 reports = 10x difficulty)

**Acceptance Criteria:**
- Legitimate users unaffected
- Spam bots slowed significantly
- False positive rate <1%

## Week 4: Integration & Testing

### Task 2.5: End-to-End Verification Flow
- [ ] Connect key generation → verification UI
- [ ] Test on iOS and Android
- [ ] Verify emoji match across platforms
- [ ] Test QR code scanning in various lighting
- [ ] User testing (5 participants)

### Task 2.6: PoW Integration
- [ ] Integrate PoW into message send flow
- [ ] Test on low-end devices
- [ ] Measure battery impact
- [ ] Optimize with ARM crypto instructions
- [ ] Document difficulty calibration process

## Deliverables

| Item | Location | Format |
|------|----------|--------|
| Safety Number | `core/crypto/safety.rs` | Rust |
| Verification UI | `mobile/lib/verification/` | Flutter |
| PoW Engine | `core/pow/` | Rust |
| Rate Limiter | `core/antispam/` | Rust |
| Tests | `tests/verification/` | Rust + Dart |

## Definition of Done

- [ ] Verification works across iOS/Android
- [ ] PoW completes in target time on all devices
- [ ] No PII collected during verification
- [ ] Code reviewed
- [ ] Demo: Verify contact, send PoW-protected message

## Blockers

- Emoji rendering differences across platforms (use Unicode code points)

## Dependencies

- Sprint 1 completion
- `qr_code_scanner` (Flutter package)
- ARM crypto extensions (for optimization)