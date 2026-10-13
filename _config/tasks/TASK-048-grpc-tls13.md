# TASK-048: Sprint 7 Task 7.5 — gRPC TLS 1.3

**ID:** TASK-048  
**Feature:** FEAT-048  
**Sprint:** Sprint 7  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Document and ship TLS 1.3 termination for gRPC `:8444` (sidecar or tonic TLS), close the `_config/deployment.md` TLS checklist item with evidence, and add a smoke test for the secure endpoint.

## Acceptance Criteria

- [ ] Production path for gRPC uses TLS 1.3 (sidecar or tonic-native)—documented and shippable
- [ ] Config/compose/certs path documented
- [ ] Smoke test proves TLS client can reach gRPC
- [ ] `_config/deployment.md` TLS 1.3 checklist item closable with recorded evidence
- [ ] No recommendation of cleartext gRPC on public interfaces
- [ ] FEAT/TASK-048 ready for promote after review

## Scope

**In**

- TLS terminator design (sidecar and/or tonic)
- Docs + smoke test + deployment checklist closure path
- Dev self-signed optional mode if needed

**Out**

- Full ACME product UI
- Live multi-node federation mesh (FEAT-050)
- Changing REST TLS story beyond what’s needed for consistency notes

## Files and Crates

`server/` gRPC modules, `Dockerfile` / compose overlays, `_config/deployment.md`, smoke scripts under `scripts/` or verify-notes

## Implementation Notes

Either approach is acceptable if documented as the supported production path. Prefer one primary path to avoid dual maintenance. Link FEAT-042 soft-gap closure.

## Test Plan

- Smoke TLS handshake (CI with test certs if feasible)
- Manual compose bring-up recorded in verify-notes

## Documentation Updates

- Promote FEAT/TASK-048 after review
- Update `_config/deployment.md`
- CHANGELOG Unreleased on implementation

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete) — smoke/automated as applicable
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes — as applicable
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
