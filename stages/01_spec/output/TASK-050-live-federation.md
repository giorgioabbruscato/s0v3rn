# TASK-050: Sprint 7 Task 7.7 — Live multi-node federation

**ID:** TASK-050  
**Feature:** FEAT-050  
**Sprint:** Sprint 7  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Prove federation handshake, relay, and user lookup against ≥2 live `sovereign-node` instances (compose), TLS-aware, with no PII in logs—closing the live federation soft gap from Sprint 6.

## Acceptance Criteria

- [x] Compose (or equivalent) topology with ≥2 live `sovereign-node` instances
- [x] Handshake, relay, and lookup succeed across nodes
- [x] TLS-aware path documented (integrates with FEAT-048 or test TLS)
- [x] Integration test or smoke script with evidence in verify-notes
- [x] No PII in federation logs
- [x] FEAT/TASK-050 ready for promote after review

## Scope

**In**

- Multi-node compose / peer config
- Live exercise of federation APIs from FEAT-043
- Smoke/integration automation or documented script

**Out**

- Global public federation network operations
- Acquiring real external partner nodes
- SQLCipher implementation (FEAT-047) except consuming encrypted DB if already present

## Files and Crates

`server/src/api/federation.rs`, `server/src/federation_client.rs`, `server/tests/federation_live.rs`, `docker-compose.federation.yml`, `scripts/federation_live_smoke.sh`, config/env

## Implementation Notes

Outbound `FederationClient` (reqwest/rustls) for handshake/relay/lookup; lookup fans out to configured peers. Dual in-process live stacks are the CI-friendly equivalent of compose; compose file provided for local dual-container mesh.

## Test Plan

- Integration/smoke: 2-node handshake → relay → lookup (`federation_live`)
- Negative: unreachable `https://` peer → clean error

## Documentation Updates

- FEAT/TASK-050 Status Done
- Operate notes in `_config/deployment.md`
- CHANGELOG Unreleased

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes — as applicable
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
