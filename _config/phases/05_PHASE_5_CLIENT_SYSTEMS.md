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

```
Master Key (Device-Specific)
  → Source: Biometric + PIN + Secure Element
  → Storage: Never leaves secure enclave
  → Usage: Derives all other keys

Identity Key (Ed25519)
  → Derived from: Master Key + optional Password
  → Backup: Shamir fragments + Seed
  → Rotation: Only on recovery

Session Keys (Double Ratchet)
  → Derived from: X3DH handshake
  → Backup: Encrypted in local DB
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

| Feature | iOS | Android | Desktop | Web |
|---------|-----|---------|---------|-----|
| Secure Enclave | ✅ | ✅ | ⚠️ | ❌ |
| Biometric Auth | ✅ | ✅ | ⚠️ | ❌ |
| Screenshot Prevention | ✅ | ✅ | ❌ | ❌ |
| Jailbreak Detection | ✅ | ✅ | ⚠️ | ❌ |
| Auto-Wipe | ✅ | ✅ | ⚠️ | ✅ |
| Recommended Use | Primary | Primary | Secondary | Emergency |

Screenshot Prevention evidence (TASK-092 / FEAT-087): Android `FLAG_SECURE` in
`MainActivity`; iOS privacy cover in `AppDelegate` + `SceneDelegate`; Flutter
`ScreenPrivacyGuard` on app inactive/background. Device app-switcher / `adb
screencap` lab notes: `stages/03_verify/output/verify-notes-task-092.md`. iOS
device verify needs full Xcode (CLT soft gap). Auto-Wipe remains product-gated
(TASK-103 / TASK-088 residual).

## Deliverables

| Item | Format | Location |
|------|--------|----------|
| Rust Core Library | Rust crate | `core/` |
| Flutter Mobile App | Dart | `mobile/` |
| Tauri Desktop App | Rust + JS | `desktop/` |
| React Web App | TypeScript | `web/` |
| FFI Bindings | Rust | `core/ffi/` |

## Acceptance Criteria

- [ ] App launches in <2 seconds
- [ ] Message send <1 second (local to network)
- [ ] Biometric auth works on all supported devices
- [ ] Offline mode fully functional
- [ ] Multi-device sync completes in <30 seconds
- [ ] Web client shows security warning

## Dependencies
- `flutter` (mobile UI)
- `tauri` (desktop)
- `react` (web)
- `sqlcipher` (encrypted DB)
- FFI libraries for Rust ↔ Dart/JS