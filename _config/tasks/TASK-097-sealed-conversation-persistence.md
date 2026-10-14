# TASK-097: Sealed / SQLCipher conversation persistence

**ID:** TASK-097  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** Done  
**Priority:** Medium  
**Audit findings:** M-12  
**MASVS:** MASVS-STORAGE-1  
**Owner area:** mobile / crypto  

Status values: Proposed | In progress | Done | Cancelled

## Goal

When durable chat/safety persistence lands, store ciphertext + non-sensitive metadata only under SQLCipher / OS-backed encryption—never plaintext message bodies or previews on disk.

## Problem summary

`MemoryConversationStore` and `MuteBlockStore` are in-memory only (“not production persistence”). Future disk writes must not introduce plaintext-at-rest.

## Acceptance Criteria

- [x] Persistence uses SQLCipher / sealed storage per FEAT-047 patterns
- [x] No plaintext message bodies in app sandbox after force-stop
- [x] Wipe on logout/lock defined and implemented
- [x] Mute/block sets follow same at-rest policy
- [x] CHANGELOG / FEAT-087 (and FEAT-047 cross-link) when Done

## Soft gaps

| Gap | Path |
|-----|------|
| Native Flutter SQLCipher (`local.db` / sqflite_sqlcipher or FFI) | Soft gap — Keystore-sealed blobs until binding lands; policy in `ClientLocalDbPolicy` / FEAT-047 |
| Device-lab force-stop sandbox grep | Human verify-notes |

## Scope

**In:** mobile conversation + safety durable stores  
**Out:** inventing a second crypto stack in Dart; server message store

## Dependencies

- **Blocked on / coordinated with:** FEAT-047 native SQLCipher (server Done; mobile SQLCipher soft gap)
- Related: TASK-091 backup exclusions

## Files and Crates

- `mobile/lib/chat/sealed_conversation_store.dart`
- `mobile/lib/chat/sealed_blob_backend.dart`
- `mobile/lib/safety/mute_block_store.dart` (`SealedMuteBlockStore`)
- `mobile/lib/security/session_data_wiper.dart`
- `crates/sovereign-storage` / FEAT-047 policy

## Implementation Notes

Durable JSON omits `plaintext` and `lastPreview`. `SessionDataWiper.onLock` / `onLogout`. Memory stores remain for tests.

## Test Plan

- [x] Unit: durable snapshot negative plaintext grep
- [x] Unit: wipe-on-lock / logout
- [ ] Device lab force-stop sandbox (human)

## Documentation Updates

- FEAT-047 + FEAT-087; CHANGELOG

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Feature/task docs complete
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] Architecture/documentation scripts pass
