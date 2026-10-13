# TASK-037: Sprint 6 Task 6.2

**ID:** TASK-037  
**Feature:** FEAT-037  
**Sprint:** Sprint 6  
**Status:** Done  

## Goal

Implement Sprint 6 Task 6.2: SQLite schema, migrations, AEAD column seal, TTL cleanup.

## Acceptance Criteria

- [x] Task 6.2 acceptance met (automated / noted soft gaps)
- [x] FEAT/TASK-037 promoted
- [x] CHANGELOG cites FEAT-037
- [x] Architecture + documentation gates

## Scope

**In:** server/src/db.rs  
**Out:** Live multi-node TLS mesh; SQLCipher native (soft gap — AEAD columns)

## Files and Crates

server/src/db.rs, Dockerfile

## Implementation Notes

Db::open migrate; seal sensitive columns; hourly cleanup_expired.

## Test Plan

`cargo test -p server`. Soft gaps: external TLS terminator, real IPFS/federation peers.

## Documentation Updates

Promote FEAT/TASK-037; questionnaire.

## Definition of Done

- [x] Code / Tests / Docs / CHANGELOG / gates
