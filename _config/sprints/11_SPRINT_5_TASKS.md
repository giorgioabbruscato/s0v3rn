# Sprint 5: Group Chat & File Encryption

**Duration:** 4 weeks  
**Phase:** 3 (Cryptography Protocol)  
**Goal:** Secure group messaging and file sharing

## Week 1-2: Group Chat Cryptography

### Task 5.1: Hierarchical Group Keys
- [ ] Implement Master Group Key (MGK) generation
- [ ] Implement Epoch Key (EK) derivation
- [ ] Implement Message Key (MK) derivation
- [ ] Add key rotation triggers (100 messages or 24h)
- [ ] Encrypt group metadata (name, avatar)

**Acceptance Criteria:**
```rust
let group = Group::create(&creator_identity, &members);
let epoch_key = group.rotate_epoch();
// All members can derive message keys from epoch
```

### Task 5.2: Member Management
- [ ] Implement add member flow (new EK distribution)
- [ ] Implement remove member flow (immediate EK rotation)
- [ ] Prevent removed members from reading new messages
- [ ] Prevent new members from reading old messages
- [ ] Handle admin role changes (MGK rotation)

**Acceptance Criteria:**
- Added member cannot read past messages
- Removed member cannot read future messages
- Key rotation completes in <5 seconds for 50 members

### Task 5.3: Group Message Flow
- [ ] Encrypt group messages with MK
- [ ] Broadcast to all current members
- [ ] Handle member device multiplicity
- [ ] Implement group message acknowledgments
- [ ] Add group size limit enforcement (200 max)

**Acceptance Criteria:**
- Group message delivered to all members
- Latency scales linearly with member count
- 200-member group functional (stress test)

## Week 3: File Encryption

### Task 5.4: File Encryption Pipeline
- [ ] Implement AES-256-GCM file encryption
- [ ] Add file chunking (256KB for Medium, 1MB for Large)
- [ ] Derive file key from session (not transmitted)
- [ ] Implement streaming encryption (for large files)
- [ ] Add progress callbacks for UI

**Acceptance Criteria:**
```rust
let encrypted = FileCipher::encrypt(&file_path, &session_key)?;
// File key derived, not stored with file
// Chunks encrypted independently
```

### Task 5.5: Erasure Coding Integration
- [ ] Implement Reed-Solomon for Medium files (7, 4)
- [ ] Implement Reed-Solomon for Large files (10, 7)
- [ ] Distribute chunks across swarm nodes
- [ ] Handle chunk loss gracefully (reconstruction)
- [ ] Add integrity verification per chunk

**Acceptance Criteria:**
- File reconstructable with 4/7 chunks (Medium)
- File reconstructable with 7/10 chunks (Large)
- Corruption detected and reported

### Task 5.6: File Size Tier Logic
- [ ] Implement automatic tier selection (<1MB, 1-50MB, >50MB)
- [ ] Apply appropriate padding per tier
- [ ] Route Large files to off-swarm storage (IPFS)
- [ ] Implement file key delivery in chat message
- [ ] Add file expiration (matches message TTL)

**Acceptance Criteria:**
- Tier selection automatic and correct
- Padding matches specification
- Large files use IPFS automatically

## Week 4: Integration & Testing

### Task 5.7: Group Chat End-to-End
- [ ] Create group with 5 members
- [ ] Exchange 100+ messages
- [ ] Add and remove members during conversation
- [ ] Verify key rotation on member changes
- [ ] Test with multi-device members

**Acceptance Criteria:**
- All members receive all messages
- Removed member loses access immediately
- No message loss during member changes

### Task 5.8: File Sharing End-to-End
- [ ] Send small file (<1MB)
- [ ] Send medium file (10MB)
- [ ] Send large file (100MB)
- [ ] Test file retrieval after node failures
- [ ] Verify file deletion on TTL expiry

**Acceptance Criteria:**
- All file sizes encrypt/decrypt correctly
- Files survive 3 node failures
- Files deleted at TTL expiry

## Deliverables

| Item | Location | Format |
|------|----------|--------|
| Group Crypto | `core/crypto/groups.rs` | Rust |
| Member Manager | `core/crypto/group_members.rs` | Rust |
| File Cipher | `core/crypto/files.rs` | Rust |
| Erasure Coding | `core/crypto/erasure.rs` | Rust |
| IPFS Integration | `core/storage/ipfs.rs` | Rust |
| Tests | `tests/crypto/groups_files/` | Rust |

## Definition of Done

- [ ] Group chat functional with 50+ members
- [ ] Member add/remove triggers key rotation
- [ ] Files encrypt/decrypt correctly at all sizes
- [ ] Erasure coding survives node failures
- [ ] Code reviewed by security engineer
- [ ] Demo: Group chat with file sharing

## Blockers

- IPFS integration complexity (may need dedicated service)
- Large file upload on mobile (battery/data concerns)

## Dependencies

- Sprint 1-4 completion
- `reed-solomon-erasure` crate
- IPFS HTTP client library
- Mobile file system access (Flutter plugins)