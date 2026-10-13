# FEAT-052: Public launch readiness milestone (M6)

**ID:** FEAT-052  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Roadmap milestone **M6 (Public Launch)** targets readiness for a public beta (roadmap success line: 1,000 beta users). Soft-gap closures for security review, native SQLCipher, gRPC TLS 1.3, live IPFS, and live federation (FEAT-046–050), plus a completed mobile beta (FEAT-051), must gate launch. This FEAT defines launch *readiness*—ops, docs, capacity/instrumentation—not marketing acquisition of 1,000 users.

## Behavior

Happy path: after FEAT-046–050 and FEAT-051 are Done (or findings/gaps triaged with linked issues and accepted residual risk), operators can self-host via Docker using the deployment runbook, TLS and federation/IPFS live paths are demonstrated, security sign-off or triage is on file, GDPR/Swiss FADP ops docs are publishable, and a capacity + instrumentation plan exists to support growth toward the roadmap user goal.

Edge cases and failure behavior:

- Security review open critical findings → M6 blocked until triage decisions are recorded (fix, accept, or defer with issue + owner).
- Any of SQLCipher / TLS / live IPFS / live federation not demonstrated → M6 blocked unless explicitly waived with issue links.
- M5 (FEAT-051) not Done → M6 blocked (mobile beta is a hard dependency).
- Failure to recruit 1,000 users → **does not** fail this FEAT (Out of scope); readiness still requires the capacity/instrumentation plan.
- Missing PII in logs is mandatory; any PII leak in launch artifacts fails acceptance.

## Architecture

Tracking + gate feature spanning client milestone M5 and production soft-gap closures:

- Server: `server/` / `sovereign-node` with SQLCipher (FEAT-047), TLS 1.3 on gRPC (FEAT-048), live IPFS peer (FEAT-049), multi-node federation (FEAT-050)
- Clients: mobile beta from FEAT-051
- Ops: `_config/deployment.md`, Docker compose/self-host path, GDPR/ops docs under `_config/` or linked runbooks
- Observability: metrics/logging plan without PII (capacity + instrumentation)

Data flow for launch demo: beta clients ↔ TLS-terminated node(s) ↔ federated peers / IPFS for large tier; encrypted blobs only; no plaintext message content on servers.

Dependencies: FEAT/TASK-046–050 and FEAT/TASK-051; Phase 5–6 checklist items in `_config/phases/05_PHASE_5_CLIENT_SYSTEMS.md` and `_config/phases/06_IMPLEMENTATION_ROADMAP.md` as cited by the sprint doc.

## Public APIs / UI Surfaces

- Docker self-host path (compose or documented image) for `sovereign-node`
- Deployment / TLS / federation operator checklists closed or waived with issues
- Launch checklist in `_config/sprints/13_SPRINT_7_TASKS.md` Task 7.9
- Capacity and instrumentation plan document (path recorded in Related Documents / sprint deliverables)

Errors/ops signals: health endpoints, TLS handshake failures, federation peer down—safe logs only.

## Security and Privacy

- External review sign-off or complete findings triage (FEAT-046)
- Native encrypted storage story (FEAT-047 + ADR) superseding AEAD-column soft gap for launch claim
- TLS 1.3 for production gRPC; live peers for IPFS/federation demos
- No PII collection by default; GDPR/FADP ops docs describe data minimization and operator duties
- Soft gaps must not be silently reintroduced in launch marketing claims

## Configuration, Limits, and TTLs

- Production TOML / `SOVEREIGN_*` as in deployment docs
- Capacity plan states target concurrency, storage growth assumptions, and scale triggers toward ~1,000 beta users
- Existing message/recovery TTLs unchanged unless a prerequisite FEAT updates them

## Testing

- Demonstrate FEAT-046–050 acceptance evidence (or triage artifacts)
- Confirm FEAT-051 M5 evidence still valid on launch candidate builds
- Smoke: Docker up → TLS gRPC → federation ≥2 nodes → IPFS large-tier path
- Docs review: deployment runbook + GDPR/ops + launch checklist
- No requirement to load-test to 1,000 real users in this FEAT; capacity plan must state how that would be measured

## Related Documents

- ADRs: native SQLCipher ADR (Sprint 7); ADR-001; `_config/architecture-decisions.md`
- Phase / sprint: `_config/phases/05_PHASE_5_CLIENT_SYSTEMS.md`; `_config/phases/06_IMPLEMENTATION_ROADMAP.md` (M6); `_config/sprints/13_SPRINT_7_TASKS.md` Task 7.9
- Tasks: TASK-052
- Prerequisites: FEAT/TASK-046, FEAT/TASK-047, FEAT/TASK-048, FEAT/TASK-049, FEAT/TASK-050, FEAT/TASK-051
- Deployment: `_config/deployment.md`
- Changelog: Unreleased item referencing FEAT-052 (on implementation / ops completion)

## How to Operate / Debug

1. Verify prerequisite FEATs 046–050 and 051 (or waiver/triage links).
2. Bring up Docker self-host path; run TLS, federation, and IPFS smokes from those FEATs’ evidence.
3. Confirm security artifact path and open-issue triage for residual findings.
4. Walk GDPR/ops docs; confirm no PII in default logs.
5. Review capacity/instrumentation plan before any public beta announcement.
6. Rollback: tear down compose stack; revoke beta build distribution; keep launch checklist unchecked until gates reopen.
