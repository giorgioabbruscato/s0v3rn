# TASK-109: Breach appendix, retention jobs, DPA checklist

**ID:** TASK-109  
**Feature:** FEAT-079  
**Sprint:** security-audit-2026-10-14 P1  
**Priority:** Medium  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Ship privacy-ops hardening before live FCM/APNs or project-hosted nodes: Art. 33/34 breach appendix with 72h clock, retention/GC jobs for prekeys/swarm/rate_limits, and a sub-processor/DPA checklist.

## Acceptance Criteria

- [x] Breach notification appendix (or runbook section) documents detection → counsel/ops escalate → 72h Art. 33 clock → Art. 34 user notice criteria; no secret/ciphertext in tickets
- [x] Retention jobs: unused/expired prekeys, used OPKs, stale swarm assignments, and rate_limit rows vacuumed per documented TTLs (Phase-4 intent, e.g. SPK ~7d)
- [x] Sub-processor / DPA checklist published for FCM, APNs, any project-hosted node, IPFS operator notes — required before enabling live push or hosted beta
- [x] Audit refs: **PRIV-006**, **PRIV-007** (breach), **PRIV-008**; executive summary P1 #9
- [x] Cross-link FEAT-063 / counsel [#8] for legal review of appendix text
- [x] FEAT/TASK docs + CHANGELOG cite FEAT-079 / TASK-109

## Scope

**In**

- Operator docs under `_config/` / `docs/`
- `server/src/db.rs` (or cron task) retention cleanup extending `cleanup_expired`
- Checklist gating live push / hosted nodes

**Out**

- DSAR erase/export APIs (TASK-105)
- Backup re-delete-on-restore (P2)
- Counsel sign-off of lawful basis (human)

## Files and Crates

`server/src/db.rs`, server cleanup scheduling, `_config/privacy/breach-notification-appendix.md`, `_config/privacy/sub-processor-dpa-checklist.md`, `_config/gdpr-fadp-ops.md`

## Implementation Notes

1. Source: `security-audit-2026-10-14/02-privacy-engineering.md` PRIV-006–008; executive P1 #9.
2. Schema v5: `used_opks.used_at`, `swarm_assign.updated_at`; legacy rows stamped “now” so GC does not wipe active state.
3. Retention: prekeys/OPKs/swarm **7d**; rate_limits **24h**; messages/vaults unchanged. Clients must refresh SPK within 7d for X3DH.
4. Counsel [#8] remains human-owned for notice/DPA legal terms — packs shipped without waiting.

## Test Plan

- [x] Unit: aged prekey/swarm/OPK/rate_limit rows removed; fresh rows retained (`retention_gc_removes_aged_prekey_swarm_opk_rate_rows`)
- [x] Doc: breach appendix has 72h clock; `./scripts/legal_pack_dry_run.sh` checks privacy artifacts

## Documentation Updates

- FEAT-079; FEAT-063; privacy ops; CHANGELOG

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
