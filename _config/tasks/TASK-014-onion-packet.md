# TASK-014: Implement 3-layer fixed 4KB onion packets

**ID:** TASK-014  
**Feature:** FEAT-014  
**Sprint:** Sprint 3  
**Status:** Done  

## Goal

Deliver Sprint 3 Task 3.1: 3-layer onion encryption with X25519 shared secrets, fixed 4096-byte packets, serialization, and per-hop decryption tests.

## Acceptance Criteria

- [x] `OnionPacket::build` output length is exactly 4096
- [x] Each hop peels only its layer; wrong secret fails closed
- [x] Inner payload recovered after 3 peels
- [x] `sovereign-network` workspace member; architecture edges clean
- [x] Gates + CHANGELOG pass

## Scope

**In:** `crates/sovereign-network` onion module  
**Out:** DHT node selection (3.2), swarm storage (3.3+)

## Files and Crates

`crates/sovereign-network/**`, FEAT/TASK-014, CHANGELOG, workspace Cargo.toml

## Implementation Notes

1. Ephemeral X25519 per layer; wrap next blob with AES-GCM key from HKDF(shared, "onion-v1").
2. Pad plaintext to fill 4096 after headers.

## Test Plan

Unit tests in onion module; coverage script.

## Documentation Updates

Promote FEAT/TASK-014; CHANGELOG; notes.

## Definition of Done

- [x] Code / Tests / Coverage / Docs / CHANGELOG / gates
