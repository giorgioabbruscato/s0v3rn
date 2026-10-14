# Phase 5: Client System Design

## Objective
Secure, user-friendly clients on all platforms with local-first architecture.

## Technical Specifications

### 5.1 Technology Stack

| Platform | Framework | Crypto | Storage |
|----------|-----------|--------|---------|
| iOS/Android | Flutter | Rust FFI | Keychain/Keystore |
| Desktop | Tauri + Rust | Native | OS Keychain |
| Web | React + WASM | WASM | IndexedDB (limited) |

### 5.2 Local Database (SQLite + SQLCipher)

**Tables:**
```sql
-- Identity
CREATE TABLE local_identity (
    sovereign_id TEXT PRIMARY KEY,
    private_key_encrypted BLOB,
    public_key_ed25519 BLOB,
    public_key_x25519 BLOB,
    recovery_seed_encrypted BLOB,
    created_at INTEGER,
    last_backup INTEGER
);

-- Contacts
CREATE TABLE contacts (
    sovereign_id TEXT PRIMARY KEY,
    display_name TEXT,
    public_key BLOB,
    safety_number_hash TEXT,
    is_verified BOOLEAN DEFAULT 0,
    trust_level TEXT DEFAULT 'tofu',
    reputation_score REAL DEFAULT 0.5
);

-- Sessions
CREATE TABLE sessions (
    session_id TEXT PRIMARY KEY,
    contact_sovereign_id TEXT,
    root_key_encrypted BLOB,
    sending_chain_key_encrypted BLOB,
    receiving_chain_keys JSON,
    message_counter INTEGER DEFAULT 0
);

-- Messages
CREATE TABLE messages (
    message_id TEXT PRIMARY KEY,
    session_id TEXT,
    direction TEXT,
    content_encrypted BLOB,
    message_type TEXT DEFAULT 'text',
    delivery_status TEXT DEFAULT 'pending',
    created_at INTEGER,
    expires_at INTEGER
);

-- Devices
CREATE TABLE linked_devices (
    device_id TEXT PRIMARY KEY,
    device_name TEXT,
    public_key BLOB,
    linked_at INTEGER,
    last_seen INTEGER,
    is_active BOOLEAN DEFAULT 1,
    revoked_at INTEGER
);

-- Groups
CREATE TABLE groups (
    group_id TEXT PRIMARY KEY,
    group_name_encrypted BLOB,
    master_group_key_encrypted BLOB,
    epoch_counter INTEGER DEFAULT 0
);

CREATE TABLE group_members (
    group_id TEXT,
    member_sovereign_id TEXT,
    role TEXT,
    joined_at INTEGER,
    PRIMARY KEY (group_id, member_sovereign_id)
);
```

### 5.3 Key Hierarchy

**Authoritative (ADR-001 / FEAT-060 evidence):** PIN derives AEAD for the sealed
identity blob; OS Keychain/Keystore holds the **opaque sealed blob** only;
biometrics are an optional session gate (never AEAD root). See
[`../beta/feat-060-biometric-integrity-evidence.md`](../beta/feat-060-biometric-integrity-evidence.md).

```
Sealed identity blob (device-local)
  → Unlock: PIN → Rust AEAD (sovereign-crypto FFI)
  → Storage: OS Keychain / Keystore (opaque ciphertext)
  → Optional gate: OS biometric (local_auth); does not unwrap AEAD

Identity Key (Ed25519 / X25519)
  → Unsealed in-process after PIN; never logged
  → Backup: Shamir fragments + BIP-39 seed (recovery flows)
  → Rotation: Only on recovery

Session Keys (Double Ratchet)
  → Derived from: X3DH handshake
  → Backup: Encrypted in local DB (SQLCipher path / sealed persistence)
  → Rotation: Every message

File Keys (AES-256)
  → Derived from: Session Key + Message ID
  → Backup: Not backed up (derived)
  → Rotation: Per file
```

### 5.4 Multi-Device Sync

**Sync Protocol:**
```
1. New device generates ephemeral key (60s TTL)
2. Display QR with fingerprint (4 emoji)
3. Primary scans → verify → confirm
4. ECDH channel established
5. Primary sends: identity, sessions, contacts
6. New device stores in secure enclave
7. Broadcast to all contacts
```

**Conflict Resolution:**
| Conflict | Strategy |
|----------|----------|
| Message from 2 devices | Both delivered (dedup on receiver) |
| Session key update | Latest timestamp wins |
| Contact modification | Merge (union) |
| Device revocation | Immediate (priority) |

### 5.5 Platform Security Features

**Legend:** ✅ CI/static evidence · 🟡 soft gap / residual · ⬜ not shipped
(product-gated) · ⚠️ limited secondary · ❌ not claimed

| Feature | iOS | Android | Desktop | Web | Evidence |
|---------|-----|---------|---------|-----|----------|
| OS sealed store (Keychain/Keystore) | 🟡 | 🟡 | ⚠️ | ❌ | FEAT-051 / TASK-094; biometric-bound wrap **not** enabled (TASK-095) |
| Biometric session gate | 🟡 | 🟡 | ⚠️ | ❌ | TASK-095 / FEAT-060; CI fixtures; device-lab human |
| Screenshot / app-switcher | 🟡 | ✅ | ❌ | ❌ | TASK-092; iOS Xcode device-lab soft gap |
| Jailbreak / root integrity | 🟡 | 🟡 | ⚠️ | ❌ | TASK-099 heuristics + policy; Play Integrity / DeviceCheck not wired; bypassable residual |
| Auto-Wipe after N fails | ⬜ | ⬜ | ⬜ | ⬜ | **Not shipped** — product-gated (TASK-088 residual); progressive PIN lockout **is** shipped |
| Recommended Use | Primary | Primary | Secondary | Emergency | Web = emergency-only with security warnings |

Cross-links: [FEAT-060 evidence](../beta/feat-060-biometric-integrity-evidence.md) ·
[FEAT-087 index](../sprints/16_MOBILE_MASVS_TASKS.md) · TASK-088 / 092 / 094 / 095 / 099.

**L2 / production claims:** FEAT-087 Critical/High engineering TASKs are closed.
Store publish, Play upload key, external audit sign-off, and device-lab rows remain
**human-owned** ([#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5)/[#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7)/[#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9)/[#13](https://github.com/giorgioabbruscato/s0v3rn/issues/13)).
Do not claim store-ready MASVS L2 until those human residuals close.

## Deliverables

| Item | Format | Location |
|------|--------|----------|
| Rust Core Library | Rust crates | `crates/` (`sovereign-crypto`, …) |
| Flutter Mobile App | Dart | `mobile/` |
| Tauri Desktop App | Rust + JS | `desktop/` |
| React Web App | TypeScript | `web/` |
| FFI Bindings | Rust | `crates/sovereign-mobile-ffi` (+ Flutter MethodChannels) |

## Acceptance Criteria

- [ ] App launches in <2 seconds (perf — device-lab)
- [ ] Message send <1 second local to network (perf — device-lab)
- [x] Biometric session gate wired; PIN remains AEAD root (TASK-095 / FEAT-060); device-lab enroll = human soft gap
- [ ] Offline mode fully functional (product/perf residual)
- [ ] Multi-device sync completes in <30 seconds (perf — device-lab)
- [x] Web client shows security warning (FEAT-058 emergency web)

## Dependencies
- `flutter` (mobile UI)
- `tauri` (desktop)
- `react` (web)
- `sqlcipher` (encrypted DB)
- FFI libraries for Rust ↔ Dart/JS