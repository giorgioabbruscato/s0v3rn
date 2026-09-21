# Phase 3: Cryptography & Data Security

## Objective
End-to-end encryption with forward secrecy and post-compromise security.

## Technical Specifications

### 3.1 Key Exchange (X3DH)

**Pre-Key Pool:**
| Key Type | Count | Rotation |
|----------|-------|----------|
| One-Time Pre-Keys (OPK) | 100 | Replenish when <20 |
| Signed Pre-Keys (SPK) | 3 | Every 7 days |
| Identity Key (IK) | 1 | Only on recovery |

**X3DH Flow:**
```
1. Alice downloads Bob's pre-keys from swarm
2. Verify SPK signature with IK_B
3. Verify OPK not used before (local counter)
4. Compute shared secret: DH(IK_A, SPK_B) + DH(EK_A, IK_B) + DH(EK_A, SPK_B) + DH(EK_A, OPK_B)
5. Derive session key with HKDF-SHA512
6. Mark OPK as used, notify swarm to delete
```

### 3.2 Double Ratchet

**Ratchet State:**
```json
{
  "session_id": "hash(ID_A || ID_B || timestamp)",
  "root_key": "encrypted_blob",
  "sending_chain_key": "encrypted_blob",
  "receiving_chain_keys": {
    "device_B_1": {"chain_key": "...", "counter": 47}
  },
  "backup_hash": "sha256(root_key + salt)"
}
```

**Properties:**
- Forward Secrecy: Past messages safe if key compromised
- Post-Compromise Security: Self-healing after 1 message
- Asynchronous: Works with offline recipients

**Resync Protocol:**
```
1. Receiver detects gap >100 messages
2. Request resync from sender
3. Sender responds with root_key (encrypted with previous session)
4. Receiver reconstructs chain (max 1000 messages)
5. If fails → new X3DH (session reset)
```

### 3.3 Group Chat Cryptography

**Hierarchical Key Structure:**
```
Master Group Key (MGK)
  → Changes when admins change
  → Encrypts Epoch Keys

Epoch Key (EK)
  → Changes every 100 messages or 24h
  → Distributed to current members only

Message Key (MK)
  → Derived from EK + counter (Double Ratchet)
  → Encrypts single message
```

**Member Change Cost:**
| Event | Action | Messages |
|-------|--------|----------|
| New member | New EK to all | O(N) |
| Member removed | New EK to remaining | O(N-1) |
| Admin change | New MGK + EK | O(2N) |

**Limit:** 200 members maximum per group

### 3.4 File Encryption

**File Size Tiers:**

| Tier | Size | Encryption | Storage | Padding |
|------|------|------------|---------|---------|
| Small | <1 MB | AES-256-GCM | Swarm 7x | Up to 4KB |
| Medium | 1-50 MB | AES-256-GCM | Swarm + RS (7,4) | 10% of size |
| Large | >50 MB | AES-256-GCM + streaming | Off-swarm (IPFS) | Metadata only |

**Key Derivation:**
```
file_key = HKDF(session_key || message_id || "file_key")
```

**Features:**
- Key not transmitted (derived by receiver)
- Chunk size: 256KB (Medium), 1MB (Large)
- Reed-Solomon (10, 7) for Large files

### 3.5 Multi-Device Sync

**Device Linking Flow:**
```
1. New device generates ephemeral key (60s TTL)
2. Display QR: {pubkey, timestamp, signature}
3. Primary scans → verify timestamp + signature
4. Show fingerprint (4 emoji) for user confirmation
5. Establish ECDH encrypted channel
6. Primary sends: identity key, session states, contacts
7. New device stores in secure enclave
8. Broadcast to all contacts
```

**Revocation:**
- Primary generates revocation certificate (signed with IK)
- Broadcast to swarm (TTL: 7 days)
- Propagated in <5 minutes
- Revoked device cannot decrypt new messages

## Deliverables

| Item | Format | Location |
|------|--------|----------|
| X3DH Implementation | Rust | `core/crypto/x3dh.rs` |
| Double Ratchet | Rust | `core/crypto/ratchet.rs` |
| Group Keys | Rust | `core/crypto/groups.rs` |
| File Encryption | Rust | `core/crypto/files.rs` |
| Device Linking | Rust + UI | `core/crypto/devices.rs` |

## Acceptance Criteria

- [ ] X3DH completes in <500ms
- [ ] Ratchet advances every message
- [ ] Group key change propagates to all members
- [ ] File decrypts only with valid session
- [ ] Revoked device blocked within 5 minutes

## Dependencies
- `curve25519-dalek` (Elliptic curves)
- `hkdf` (Key derivation)
- `aes-gcm` (Symmetric encryption)
- `reed-solomon-erasure` (File coding)
```
