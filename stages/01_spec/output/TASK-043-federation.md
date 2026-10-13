# TASK-043: Sprint 6 Task 6.8

**ID:** TASK-043  
**Feature:** FEAT-043  
**Sprint:** Sprint 6  
**Status:** Done  

## Goal

Implement Sprint 6 Task 6.8: Federation handshake, relay, and user lookup.

## Acceptance Criteria

- [x] Task 6.8 acceptance met (automated / noted soft gaps)
- [x] FEAT/TASK-043 promoted
- [x] CHANGELOG cites FEAT-043
- [x] Architecture + documentation gates

## Scope

**In:** server/src/api/federation.rs  
**Out:** Live multi-node TLS mesh; SQLCipher native (soft gap — AEAD columns)

## Files and Crates

server/src/api/federation.rs, Dockerfile

## Implementation Notes

handshake with DPA; relay; lookup home server.

## Test Plan

`cargo test -p server`. Soft gaps: external TLS terminator, real IPFS/federation peers.

## Documentation Updates

Promote FEAT/TASK-043; questionnaire.

## Definition of Done

- [x] Code / Tests / Docs / CHANGELOG / gates
