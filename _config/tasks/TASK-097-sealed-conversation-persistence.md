# TASK-097: Sealed / SQLCipher conversation persistence

**ID:** TASK-097  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** In progress  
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

- [ ] Persistence uses SQLCipher / sealed storage per FEAT-047 patterns
- [ ] No plaintext message bodies in app sandbox after force-stop
- [ ] Wipe on logout/lock defined and implemented
- [ ] Mute/block sets follow same at-rest policy
- [ ] CHANGELOG / FEAT-087 (and FEAT-047 cross-link) when Done

## Scope

**In:** mobile conversation + safety durable stores  
**Out:** inventing a second crypto stack in Dart; server message store

## Dependencies

- **Blocked on / coordinated with:** FEAT-047 native SQLCipher
- Related: TASK-091 backup exclusions

## Files and Crates

- `mobile/lib/chat/conversation_store.dart`
- `mobile/lib/safety/mute_block_store.dart`
- `crates/sovereign-storage` / FEAT-047

## Implementation Notes

Keep stores abstract so memory implementation remains for tests until SQLCipher mobile path is ready.

## Test Plan

- After force-stop, sandbox file grep/negative test for plaintext bodies
- Unit tests for wipe-on-lock

## Documentation Updates

- FEAT-047 + FEAT-087; CHANGELOG

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Feature/task docs complete
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] Architecture/documentation scripts pass
