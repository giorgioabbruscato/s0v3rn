# TASK-084: Secure-by-default node networking and REST hardening

**ID:** TASK-084  
**Feature:** FEAT-078  
**Sprint:** security-audit-2026-10-14 P0  
**Priority:** High  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Harden insecure defaults (public bind, federation on, optional gRPC TLS, demo DB key) and add explicit REST body limits / CORS allow-list / security headers so naive deploys do not expose the full unauthenticated attack surface (security-audit **SC-HIGH-004**; sample-key refuse detail owned with TASK-104).

## Acceptance Criteria

- [x] Default bind `127.0.0.1` for REST and gRPC (or equivalent loopback-first profile)
- [x] Refuse start if public bind without TLS+auth flags; HTTPS for REST (or documented proxy+HSTS); `grpc_tls.require=true` off-loopback
- [x] Federation disabled by default until peer auth (TASK-085) is real
- [x] Require env-provided DB key in prod profile (no demo `db_key_hex` in prod) — coordinate exact sample-key refuse with TASK-104
- [x] Document reverse-proxy TLS for REST
- [x] Explicit `DefaultBodyLimit`; if browser clients supported, CORS allow-list (never reflect arbitrary `Origin` with credentials); baseline security headers via tower-http or proxy
- [x] `GET /health` remains minimal status-only (audit **[Info] API8** Accepted Risk — do not expand)
- [x] Audit refs: **[High] API8: Insecure-by-default node networking and secrets**; **[Medium] API8: No explicit body limits, CORS policy, or security headers**; security-audit **SC-HIGH-004**; Hunt H3/H6
- [x] Extends Done TASK-036; CHANGELOG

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

1. `tower-http` CORS + `set-header` layers wired for allow-list and baseline headers.
2. `http.tls_terminated` asserts reverse-proxy TLS+HSTS for non-lab public REST (no in-process HTTPS).
3. Body limit coordinated with TASK-082 `abuse.body_limit_bytes`.
4. Lab Compose overlays set `0.0.0.0` binds explicitly with `SOVEREIGN_LAB=true`.

## Test Plan

- Prod profile without key/TLS → exit
- Oversized body → `413`
- Evil `Origin` → no ACAO reflect

## Documentation Updates

- FEAT-036 / FEAT-078; self-host quickstart; CHANGELOG

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
