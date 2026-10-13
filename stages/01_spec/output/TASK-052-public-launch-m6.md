# TASK-052: Sprint 7 Task 7.9 — Public launch readiness (M6)

**ID:** TASK-052  
**Feature:** FEAT-052  
**Sprint:** Sprint 7  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Close roadmap milestone **M6 (Public Launch)** as a *readiness* gate: confirm security, storage, TLS, live IPFS/federation, and mobile beta prereqs; ship Docker self-host + GDPR/ops docs; and produce a capacity/instrumentation plan toward the roadmap’s 1,000-beta-user goal—without treating user acquisition itself as engineering acceptance.

## Acceptance Criteria

- [x] FEAT/TASK-046: pack Done; sign-off human-owned — waived via [#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7) (+ #5/#6)
- [x] FEAT/TASK-047 native SQLCipher demonstrated (+ ADR-002)
- [x] FEAT/TASK-048 gRPC TLS 1.3 smoke + deployment docs
- [x] FEAT/TASK-049 live IPFS path demonstrated
- [x] FEAT/TASK-050 live federation demonstrated
- [x] FEAT/TASK-051 mobile beta M5 Done
- [x] Docker self-host path documented (`_config/deployment.md` + compose overlays in pack)
- [x] GDPR / Swiss FADP ops docs (`_config/gdpr-fadp-ops.md`); legal finalization [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8)
- [x] Launch checklist Task 7.9 completed with waivers
- [x] Capacity and instrumentation plan (`_config/capacity-instrumentation-plan.md`)
- [x] **Out:** acquiring 1,000 users; store upload [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9)
- [x] FEAT-052 / TASK-052 Done; CHANGELOG cites FEAT-052

## Scope

**In:** readiness pack, evidence index, GDPR ops doc, capacity plan, waivers/issues  
**Out:** store upload, cloud prod deploy, user acquisition, implementing 046–051

## Files and Crates

- `_config/m6-launch-readiness-pack.md`
- `_config/gdpr-fadp-ops.md`
- `_config/capacity-instrumentation-plan.md`
- `stages/03_verify/output/verify-notes-feat-052.md`

## Implementation Notes

1. Aggregate 046–051 evidence; do not re-implement soft gaps.
2. Human-owned auditor/legal/store → GitHub issues + explicit waivers.
3. Promote FEAT-053 at Sprint 7 close for Roadmap Task 8.1.

## Test Plan

- Checklist vs verify-notes-feat-046…051
- Dry-run commands in M6 pack (local)
- `python3 scripts/validate_architecture.py` + `check_documentation.py`

## Documentation Updates

- Sprint 7 Task 7.9 + DoD boxes
- Roadmap M6 **Done**; FEAT-053 promoted for 8.1
- Questionnaire → FEAT-053

## Definition of Done

- [x] Readiness artifacts (not “1,000 users acquired”)
- [x] Prerequisite gates 046–051 → 052 satisfied or waived with issues
- [x] Feature/task docs complete
- [x] CHANGELOG Unreleased lists FEAT-052
- [x] Architecture + documentation gates pass
- [x] Launch checklist state recorded in sprint doc
