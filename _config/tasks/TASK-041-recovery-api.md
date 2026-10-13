# TASK-041: Sprint 6 Task 6.6

**ID:** TASK-041  
**Feature:** FEAT-041  
**Sprint:** Sprint 6  
**Status:** Done  

## Goal

Implement Sprint 6 Task 6.6: Recovery vault API with 24h TTL.

## Acceptance Criteria

- [x] Task 6.6 acceptance met (automated / noted soft gaps)
- [x] FEAT/TASK-041 promoted
- [x] CHANGELOG cites FEAT-041
- [x] Architecture + documentation gates

## Scope

**In:** server/src/api/recovery.rs  
**Out:** Live multi-node TLS mesh; SQLCipher native (soft gap — AEAD columns)

## Files and Crates

server/src/api/recovery.rs, Dockerfile

## Implementation Notes

POST/GET vault; guardian token; single retrieve delete.

## Test Plan

`cargo test -p server`. Soft gaps: external TLS terminator, real IPFS/federation peers.

## Documentation Updates

Promote FEAT/TASK-041; questionnaire.

## Definition of Done

- [x] Code / Tests / Docs / CHANGELOG / gates
