# TASK-050: Sprint 7 Task 7.7 — Live multi-node federation

**ID:** TASK-050  
**Feature:** FEAT-050  
**Sprint:** Sprint 7  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Prove federation handshake, relay, and user lookup against ≥2 live `sovereign-node` instances (compose), TLS-aware, with no PII in logs—closing the live federation soft gap from Sprint 6.

## Acceptance Criteria

- [ ] Compose (or equivalent) topology with ≥2 live `sovereign-node` instances
- [ ] Handshake, relay, and lookup succeed across nodes
- [ ] TLS-aware path documented (integrates with FEAT-048 or test TLS)
- [ ] Integration test or smoke script with evidence in verify-notes
- [ ] No PII in federation logs
- [ ] FEAT/TASK-050 ready for promote after review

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

`server/src/api/federation.rs`, compose/Docker files, config examples, integration/smoke tests

## Implementation Notes

Build on FEAT-043 logic; prefer real HTTP/gRPC between containers over mocked peers. Coordinate with FEAT-048 for TLS-aware smoke. TDD where automated tests are feasible.

## Test Plan

- Integration/smoke: 2-node handshake → relay → lookup
- Negative: peer down / bad TLS (as feasible)

## Documentation Updates

- Promote FEAT/TASK-050 after review
- Operate notes for multi-node compose
- CHANGELOG Unreleased on implementation

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes — as applicable
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
