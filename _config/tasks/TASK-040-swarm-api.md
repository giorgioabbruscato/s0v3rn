# TASK-040: Sprint 6 Task 6.5

**ID:** TASK-040  
**Feature:** FEAT-040  
**Sprint:** Sprint 6  
**Status:** Done  

## Goal

Implement Sprint 6 Task 6.5: Hash-based swarm assignment and rotation API.

## Acceptance Criteria

- [x] Task 6.5 acceptance met (automated / noted soft gaps)
- [x] FEAT/TASK-040 promoted
- [x] CHANGELOG cites FEAT-040
- [x] Architecture + documentation gates

## Scope

**In:** server/src/api/swarm.rs  
**Out:** Live multi-node TLS mesh; SQLCipher native (soft gap — AEAD columns)

## Files and Crates

server/src/api/swarm.rs, Dockerfile

## Implementation Notes

GET swarm; POST rotate; deterministic 7-node assign.

## Test Plan

`cargo test -p server`. Soft gaps: external TLS terminator, real IPFS/federation peers.

## Documentation Updates

Promote FEAT/TASK-040; questionnaire.

## Definition of Done

- [x] Code / Tests / Docs / CHANGELOG / gates
