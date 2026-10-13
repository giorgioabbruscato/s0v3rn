# TASK-042: Sprint 6 Task 6.7

**ID:** TASK-042  
**Feature:** FEAT-042  
**Sprint:** Sprint 6  
**Status:** Done  

## Goal

Implement Sprint 6 Task 6.7: Node-to-node gRPC NodeService RPCs.

## Acceptance Criteria

- [x] Task 6.7 acceptance met (automated / noted soft gaps)
- [x] FEAT/TASK-042 promoted
- [x] CHANGELOG cites FEAT-042
- [x] Architecture + documentation gates

## Scope

**In:** server/src/grpc.rs, proto/node.proto  
**Out:** Live multi-node TLS mesh; SQLCipher native (soft gap — AEAD columns)

## Files and Crates

server/src/grpc.rs, proto/node.proto, Dockerfile

## Implementation Notes

RouteMessage SyncSwarmState ReportNodeStatus RequestPreKey.

## Test Plan

`cargo test -p server`. Soft gaps: external TLS terminator, real IPFS/federation peers.

## Documentation Updates

Promote FEAT/TASK-042; questionnaire.

## Definition of Done

- [x] Code / Tests / Docs / CHANGELOG / gates
