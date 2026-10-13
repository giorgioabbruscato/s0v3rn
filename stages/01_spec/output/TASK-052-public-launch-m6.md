# TASK-052: Sprint 7 Task 7.9 — Public launch readiness (M6)

**ID:** TASK-052  
**Feature:** FEAT-052  
**Sprint:** Sprint 7  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Close roadmap milestone **M6 (Public Launch)** as a *readiness* gate: confirm security, storage, TLS, live IPFS/federation, and mobile beta prereqs; ship Docker self-host + GDPR/ops docs; and produce a capacity/instrumentation plan toward the roadmap’s 1,000-beta-user goal—without treating user acquisition itself as engineering acceptance.

## Acceptance Criteria

- [ ] FEAT/TASK-046 (external security review): sign-off received **or** findings triage complete with issues filed and residual risk accepted by owners
- [ ] FEAT/TASK-047 (native SQLCipher): demonstrated per that task’s acceptance (+ ADR)
- [ ] FEAT/TASK-048 (gRPC TLS 1.3): production termination path documented and smoke-tested; deployment TLS checklist item closable
- [ ] FEAT/TASK-049 (live IPFS): configurable live peer path demonstrated (local daemon or compose)
- [ ] FEAT/TASK-050 (live federation): ≥2 live `sovereign-node` instances handshake/relay/lookup; TLS-aware; no PII logs
- [ ] FEAT/TASK-051 (mobile beta M5): Done (hard dependency)
- [ ] Docker self-host path documented and runnable from clean host following `_config/deployment.md` (or linked runbook)
- [ ] GDPR / Swiss FADP ops docs suitable for public beta operators (data minimization, no-PII defaults, retention/TTL pointers)
- [ ] Launch checklist in `_config/sprints/13_SPRINT_7_TASKS.md` Task 7.9 completed or items waived with issues
- [ ] **In:** capacity and instrumentation plan published (metrics, log redaction, scale assumptions) to support growth toward ~1,000 beta users
- [ ] **Out (explicit):** acquiring 1,000 real users (ops/marketing); failure to hit that count does not block this TASK
- [ ] FEAT-052 / TASK-052 docs promoted after review; CHANGELOG Unreleased cites FEAT-052 when readiness work lands

## Scope

**In**

- Milestone gate tracking for M6 readiness
- Aggregation of evidence from FEAT/TASK-046–051
- Deployment runbook closure / Docker self-host verification
- GDPR/ops documentation updates for public beta
- Capacity + instrumentation plan (targets, signals, no-PII metrics)
- Sprint Task 7.9 launch checklist

**Out**

- Acquiring or onboarding 1,000 real users (marketing/community ops)
- Implementing FEAT-046–051 themselves (separate tasks; this task consumes their Done state)
- Full Tauri desktop / React web productization beyond what M5 deferred
- Paid infra procurement or legal entity setup outside documented operator duties

## Files and Crates

- `_config/deployment.md` and related ops docs
- Docker / compose under `server/` (as established by prior sprints + FEAT-048–050)
- Capacity/instrumentation plan (path TBD at implement time; link from FEAT-052 Related Documents—e.g. `_config/` or `stages/03_verify/output/`)
- `_config/sprints/13_SPRINT_7_TASKS.md` Task 7.9
- `_config/features/FEAT-052-public-launch-m6.md`, `_config/tasks/TASK-052-public-launch-m6.md`

## Implementation Notes

1. Do not start M6 closure until 046–050 + 051 acceptance (or written triage/waivers) is linkable.
2. Prefer forward references and evidence indexes over rewriting Done FEAT-036–043 soft-gap “Out” sections.
3. Capacity plan should state: expected concurrent users/devices, storage growth, federation fan-out, alerting on error rates—not vanity dashboards with PII.
4. Keep launch claims honest: soft gaps closed only when their FEATs are Done.
5. Human-owned steps (auditor engagement, legal copy finalization) may remain owner-checked with artifacts linked.

## Test Plan

- Checklist review against FEAT-046–051 evidence paths
- Operator dry-run: clone → docker compose/up → health + TLS + federation + IPFS smokes
- Docs gate: `python3 scripts/check_documentation.py` after promote
- No mandatory production load test to 1,000 users; plan must describe how capacity would be validated

## Documentation Updates

- Promote FEAT-052 / TASK-052 after human review
- Deployment + GDPR/ops docs; capacity/instrumentation plan
- Mark Sprint 7 Task 7.9 when complete
- CHANGELOG Unreleased → FEAT-052 when readiness work lands (not on pure spec promote)

## Definition of Done

- [ ] Readiness artifacts (docs, evidence index, capacity/instrumentation plan)—not “1,000 users acquired”
- [ ] Prerequisite gates: 046–050 + 051 → 052 satisfied or waived with issues
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT (on completion)
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass where code/docs touched
- [ ] Launch checklist state recorded in sprint doc
