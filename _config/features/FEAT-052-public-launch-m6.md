# FEAT-052: Public launch readiness milestone (M6)

**ID:** FEAT-052  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Roadmap milestone **M6 (Public Launch)** targets readiness for a public beta (roadmap success line: 1,000 beta users). Soft-gap closures for security review, native SQLCipher, gRPC TLS 1.3, live IPFS, and live federation (FEAT-046–050), plus a completed mobile beta (FEAT-051), must gate launch. This FEAT defines launch *readiness*—ops, docs, capacity/instrumentation—not marketing acquisition of 1,000 users.

## Behavior

Happy path: after FEAT-046–050 and FEAT-051 are Done (or findings/gaps triaged with linked issues and accepted residual risk), operators can self-host via Docker using the deployment runbook, TLS and federation/IPFS live paths are demonstrated, security sign-off or triage is on file, GDPR/Swiss FADP ops docs are publishable, and a capacity + instrumentation plan exists to support growth toward the roadmap user goal.

## Architecture

- Pack: `_config/m6-launch-readiness-pack.md` (evidence index + dry-run)
- Ops: `_config/deployment.md`, compose overlays (TLS / federation / IPFS), `_config/gdpr-fadp-ops.md`
- Capacity: `_config/capacity-instrumentation-plan.md`
- Human-owned: [#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7) sign-off, [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8) legal copy, [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9) store upload (Out)

## Public APIs / UI Surfaces

- Docker/compose self-host path (local) documented in pack + deployment.md
- Launch checklist Task 7.9 completed with waivers

## Security and Privacy

- 046 pack Done; real auditor sign-off human-owned (#7) — waived for engineering readiness
- 047–050 demonstrated; no PII in launch artifacts
- **Never:** store upload, cloud prod deploy, live user acquisition as Done criteria

## Configuration, Limits, and TTLs

See capacity plan + deployment TOML/`SOVEREIGN_*`.

## Testing

- Evidence index for 046–051 verify-notes
- Operator dry-run commands in M6 pack (local smokes)
- Docs gates pass

## Related Documents

- ADRs: ADR-001; ADR-002; `_config/architecture-decisions.md`
- Tasks: TASK-052
- Pack: `_config/m6-launch-readiness-pack.md`
- GDPR/FADP: `_config/gdpr-fadp-ops.md`
- Capacity: `_config/capacity-instrumentation-plan.md`
- Sprint Task 7.9; `stages/03_verify/output/verify-notes-feat-052.md`
- Next: FEAT-053 (Sprint 8 Task 8.1)

## How to Operate / Debug

1. Walk `_config/m6-launch-readiness-pack.md` dry-run (local only).
2. Do not announce public beta until #7 sign-off/triage and #8 legal copy close if required by owners.
3. Store distribution remains #9 / Roadmap 10.1.
