# Phase 1: Identity & Trust Model

## Objective
Define user identity without PII. User = Private Key.

## Technical Specifications

### 1.1 Key Generation

**Algorithm:**
- Identity: Ed25519 (signatures)
- Key Exchange: X25519 (Diffie-Hellman)
- Key Length: 256-bit

**Public ID Format:**
```
Sov_ + Base58Check(public_key) = ~40-50 characters
Example: Sov_8xK9mP2vL4qR7nT3wY...
```

**Implementation Requirements:**
- Generate keys locally (offline)
- Never transmit private key
- Store in secure enclave (iOS Keychain / Android Keystore)

### 1.2 Recovery Cascade (3-Tier)

```
Tier 1: Paper Seed Phrase (12-24 words BIP-39)
  - Availability: 100% (if stored)
  - Implementation: BIP-39 standard library

Tier 2: Shamir + Human Guardians (N=5, K=3)
  - Availability: 87%
  - Implementation: Shamir Secret Sharing
  - Async recovery protocol (vault with 24h TTL)

Tier 3: Cloud Shard + Password
  - Availability: 70%
  - Implementation: AES-256-GCM + PBKDF2 (100k iterations)
  - Encrypted hint for password recovery
```

**Recovery Flow:**
```
1. User initiates recovery → broadcast to guardians
2. Each guardian verifies identity (security question)
3. Guardian sends fragment → Temporary Vault (24h TTL)
4. Client collects K fragments → reconstruct locally
5. Vault self-destructs
```

### 1.3 Identity Verification

**Safety Number Algorithm:**
```
HMAC-SHA512(PublicKey_A || PublicKey_B || "SovereignChat_v3")
→ 6 emoji (2048 dictionary) + 4 decimal digits
→ Collision probability: 1 in 2^78
```

**Verification Methods:**
| Method | Security | Implementation |
|--------|----------|----------------|
| Emoji + Checksum | ⭐⭐⭐⭐⭐ | Local comparison |
| QR Code In-Person | ⭐⭐⭐⭐⭐ | Mutual scan |
| Video Call | ⭐⭐⭐⭐ | In-app encrypted |
| Audio Fingerprint | ⭐⭐⭐⭐ | DTMF-like tones |
| TOFU | ⭐⭐ | Low-risk only |

### 1.4 Proof-of-Work (Anti-Spam)

**Difficulty Calculation:**
```python
base_difficulty = 1000
device_factor = device_benchmark / reference_benchmark
reputation_factor = 0.5 to 5.0 (based on spam reports)
trust_factor = 0.1 to 1.0 (based on recipient relationship)

final_difficulty = base * reputation * trust / device
clamp(final_difficulty, min=100, max=50000)
```

**Features:**
- Device fingerprinting (hashed, non-reversible)
- Progressive rate limiting after 50 messages/hour to strangers
- Behavioral analysis (typing pattern, activity time)

## Deliverables

| Item | Format | Location |
|------|--------|----------|
| Key Generation Module | Rust crate | `core/crypto/keys.rs` |
| Recovery System | Rust + UI | `core/recovery/` |
| Verification UI | Flutter widget | `mobile/lib/verification/` |
| PoW Engine | Rust | `core/pow/` |

## Acceptance Criteria

- [ ] Keys generate in <2 seconds on mid-range device
- [ ] Recovery works with 3/5 guardians
- [ ] Emoji verification matches on both devices
- [ ] PoW completes in 1-2 seconds (reference device)
- [ ] No PII stored anywhere

## Dependencies
- libsodium (via Rust `sodiumoxide` or `oregon-trail`)
- BIP-39 library
- Shamir Secret Sharing library
- Flutter for UI components
```
