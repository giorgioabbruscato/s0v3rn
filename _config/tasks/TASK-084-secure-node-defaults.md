# TASK-084: Secure-by-default node networking and REST hardening

**ID:** TASK-084  
**Feature:** FEAT-078  
**Sprint:** security-audit-2026-10-14 P0  
**Priority:** High  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Harden insecure defaults (public bind, federation on, optional gRPC TLS, demo DB key) and add explicit REST body limits / CORS allow-list / security headers so naive deploys do not expose the full unauthenticated attack surface (security-audit **SC-HIGH-004**; sample-key refuse detail owned with TASK-104).

## Acceptance Criteria

- [ ] Default bind `127.0.0.1` for REST and gRPC (or equivalent loopback-first profile)
- [ ] Refuse start if public bind without TLS+auth flags; HTTPS for REST (or documented proxy+HSTS); `grpc_tls.require=true` off-loopback
- [ ] Federation disabled by default until peer auth (TASK-085) is real
- [ ] Require env-provided DB key in prod profile (no demo `db_key_hex` in prod) — coordinate exact sample-key refuse with TASK-104
- [ ] Document reverse-proxy TLS for REST
- [ ] Explicit `DefaultBodyLimit`; if browser clients supported, CORS allow-list (never reflect arbitrary `Origin` with credentials); baseline security headers via tower-http or proxy
- [ ] `GET /health` remains minimal status-only (audit **[Info] API8** Accepted Risk — do not expand)
- [ ] Audit refs: **[High] API8: Insecure-by-default node networking and secrets**; **[Medium] API8: No explicit body limits, CORS policy, or security headers**; security-audit **SC-HIGH-004**; Hunt H3/H6
- [ ] Extends Done TASK-036; CHANGELOG

## Scope

**In**

- `server/config/default.toml`, `server/src/config.rs`, `server/src/main.rs`, `server/src/api/mod.rs`
- Deployment docs

**Out**

- Implementing full capability auth (TASK-078) — this task fails closed if flags missing
- gRPC mTLS details (TASK-083)

## Files and Crates

`server/config/default.toml`, `server/src/config.rs`, `server/src/api/mod.rs`, `_config/deployment.md`

## Implementation Notes

1. `tower-http` is already a dependency but unused — wire layers intentionally.
2. Web smoke client CORS: define allow-list before enabling credentials.
3. Coordinate body limit with TASK-082 message size caps.

## Test Plan

- Prod profile without key/TLS → exit
- Oversized body → `413`
- Evil `Origin` → no ACAO reflect

## Documentation Updates

- FEAT-036 / FEAT-078; self-host quickstart; CHANGELOG

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
