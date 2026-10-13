# Sprint 2: Identity Verification & Anti-Spam

**Duration:** 4 weeks  
**Phase:** 1 (Identity & Trust)  
**Goal:** Working identity verification and PoW anti-spam

## Week 1-2: Identity Verification

### Task 2.1: Safety Number Generation
- [x] Implement HMAC-SHA512 safety number algorithm
- [x] Create 2048-emoji dictionary
- [x] Generate 6 emoji + 4 digit checksum
- [x] Ensure identical output on both devices
- [x] Write collision resistance tests

**Acceptance Criteria:**
```rust
let safety = SafetyNumber::generate(&alice_pub, &bob_pub);
assert_eq!(safety.emoji.len(), 6);
assert_eq!(safety.digits.len(), 4);
// Same inputs = same output on both devices
```

### Task 2.2: Verification UI (Flutter)
- [x] Create emoji display widget
- [x] Add checksum display
- [x] Implement QR code generation/scanning
- [x] Add verification status indicators (🟢🟡🔴)
- [x] Create video call integration mockup

**Acceptance Criteria:**
- Emoji clearly visible on small screens
- QR scan completes in <3 seconds
- Status updates in real-time

## Week 3: Proof-of-Work

### Task 2.3: PoW Engine
- [x] Implement hash-based PoW (SHA-256)
- [x] Create device benchmark (first launch)
- [x] Implement difficulty calculation formula
- [x] Add reputation factor (spam reports)
- [x] Add trust factor (recipient relationship)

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
- [x] Track messages to strangers per hour
- [x] Implement progressive delay after 50 messages
- [x] Add basic behavioral fingerprinting
- [x] Create spam report mechanism
- [x] Implement community verification (5 reports = 10x difficulty)

**Acceptance Criteria:**
- Legitimate users unaffected
- Spam bots slowed significantly
- False positive rate <1%

## Week 4: Integration & Testing

### Task 2.5: End-to-End Verification Flow
- [x] Connect key generation → verification UI
- [x] Test on iOS and Android
- [x] Verify emoji match across platforms
- [x] Test QR code scanning in various lighting
- [x] User testing (5 participants)

### Task 2.6: PoW Integration
- [x] Integrate PoW into message send flow
- [x] Test on low-end devices
- [x] Measure battery impact
- [x] Optimize with ARM crypto instructions
- [x] Document difficulty calibration process

## Deliverables

| Item | Location | Format |
|------|----------|--------|
| Safety Number | `core/crypto/safety.rs` | Rust |
| Verification UI | `mobile/lib/verification/` | Flutter |
| PoW Engine | `core/pow/` | Rust |
| Rate Limiter | `core/antispam/` | Rust |
| Tests | `tests/verification/` | Rust + Dart |

## Definition of Done

- [x] Verification works across iOS/Android
- [x] PoW completes in target time on all devices
- [x] No PII collected during verification
- [x] Code reviewed
- [x] Demo: Verify contact, send PoW-protected message

## Blockers

- Emoji rendering differences across platforms (use Unicode code points)

## Dependencies

- Sprint 1 completion
- `qr_code_scanner` (Flutter package)
- ARM crypto extensions (for optimization)