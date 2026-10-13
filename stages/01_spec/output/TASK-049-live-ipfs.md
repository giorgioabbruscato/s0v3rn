# TASK-049: Sprint 7 Task 7.6 — Live IPFS peer

**ID:** TASK-049  
**Feature:** FEAT-049  
**Sprint:** Sprint 7  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Replace the IPFS stub-only Large-tier path with a configurable live Kubo/HTTP API peer, and add an integration test for Large-tier upload/fetch against a local daemon or documented compose service.

## Acceptance Criteria

- [ ] Configurable live IPFS HTTP API peer (TOML/env)
- [ ] Large-tier upload/fetch works against live peer
- [ ] Integration test against local daemon or documented compose service
- [ ] Stub retained for offline unit tests
- [ ] Timeouts/errors safe; no PII/plaintext in logs
- [ ] FEAT/TASK-049 ready for promote after review

## Scope

**In**

- Live IPFS client path in `sovereign-storage` (and server wiring as needed)
- Compose/docs for local Kubo
- Integration test + config

**Out**

- Public gateway dependency as sole production path
- Changing E2EE file cipher (FEAT-031/035)
- Multi-cloud pinning marketplace

## Files and Crates

`crates/sovereign-storage/src/ipfs.rs` (or successor), server config, compose overlay, integration tests

## Implementation Notes

Keep FEAT-033 tier/TTL semantics. Prefer Kubo HTTP API. Document CI optional job if daemon not always available.

## Test Plan

- Unit: stub behavior unchanged
- Integration: put/get(/delete) Large-tier against live daemon
- TDD: integration test red until client wired

## Documentation Updates

- Promote FEAT/TASK-049 after review
- Operate notes for compose IPFS
- CHANGELOG Unreleased on implementation

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
