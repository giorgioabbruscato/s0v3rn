# TASK-036: Sprint 6 Task 6.1

**ID:** TASK-036  
**Feature:** FEAT-036  
**Sprint:** Sprint 6  
**Status:** Done  

## Goal

Implement Sprint 6 Task 6.1: Server binary, TOML config, env overrides, health.

## Acceptance Criteria

- [x] Task 6.1 acceptance met (automated / noted soft gaps)
- [x] FEAT/TASK-036 promoted
- [x] CHANGELOG cites FEAT-036
- [x] Architecture + documentation gates

## Scope

**In:** server/src/config.rs, main.rs, config/default.toml  
**Out:** Live multi-node TLS mesh; SQLCipher native (soft gap — AEAD columns)

## Files and Crates

server/src/config.rs, main.rs, config/default.toml, Dockerfile

## Implementation Notes

sovereign-node loads TOML; SOVEREIGN_* env; /health; auto node id.

## Test Plan

`cargo test -p server`. Soft gaps: external TLS terminator, real IPFS/federation peers.

## Documentation Updates

Promote FEAT/TASK-036; questionnaire.

## Definition of Done

- [x] Code / Tests / Docs / CHANGELOG / gates
