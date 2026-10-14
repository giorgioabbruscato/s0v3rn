# TASK-109: Breach appendix, retention jobs, DPA checklist

**ID:** TASK-109  
**Feature:** FEAT-079  
**Sprint:** security-audit-2026-10-14 P1  
**Priority:** Medium  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Ship privacy-ops hardening before live FCM/APNs or project-hosted nodes: Art. 33/34 breach appendix with 72h clock, retention/GC jobs for prekeys/swarm/rate_limits, and a sub-processor/DPA checklist.

## Acceptance Criteria

- [ ] Breach notification appendix (or runbook section) documents detection → counsel/ops escalate → 72h Art. 33 clock → Art. 34 user notice criteria; no secret/ciphertext in tickets
- [ ] Retention jobs: unused/expired prekeys, used OPKs, stale swarm assignments, and rate_limit rows vacuumed per documented TTLs (Phase-4 intent, e.g. SPK ~7d)
- [ ] Sub-processor / DPA checklist published for FCM, APNs, any project-hosted node, IPFS operator notes — required before enabling live push or hosted beta
- [ ] Audit refs: **PRIV-006**, **PRIV-007** (breach), **PRIV-008**; executive summary P1 #9
- [ ] Cross-link FEAT-063 / counsel [#8] for legal review of appendix text
- [ ] FEAT/TASK docs + CHANGELOG cite FEAT-079 / TASK-109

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

`server/src/db.rs`, server cleanup scheduling, `_config/gdpr-fadp-ops.md` (or new breach appendix), DPA checklist markdown

## Implementation Notes

1. Source: `security-audit-2026-10-14/02-privacy-engineering.md` PRIV-006–008; executive P1 #9.
2. Retention must not break online X3DH needs — document SPK/OPK windows.
3. DPA checklist can be checklist-only until counsel fills legal terms.

## Test Plan

- Unit/integration: aged prekey/swarm/rate_limit rows removed; fresh rows retained
- Doc review: breach appendix has 72h clock and escalation owners

## Documentation Updates

- FEAT-079; FEAT-063; privacy ops; CHANGELOG

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
