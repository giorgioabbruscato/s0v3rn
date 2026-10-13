# M6 Public launch readiness pack (FEAT-052)

**Status:** Engineering readiness **Done** (Sprint 7 Task 7.9)  
**Date:** 2026-10-14  
**Out of scope (never claimed Done here):** App Store/Play upload, cloud production deploy, acquiring 1,000 real users.

## Prerequisite evidence index

| FEAT | Topic | Status | Evidence |
|------|-------|--------|----------|
| 046 | External security review pack | Done (engagement human-owned) | `_config/security-review-scope-pack.md`, sign-off placeholder, [#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5), [#6](https://github.com/giorgioabbruscato/s0v3rn/issues/6), [#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7) |
| 047 | Native SQLCipher + ADR-002 | Done | `verify-notes-feat-047.md`, ADR-002 Accepted |
| 048 | gRPC TLS 1.3 | Done | `verify-notes-feat-048.md`, `scripts/grpc_tls_smoke.sh` |
| 049 | Live IPFS | Done | `verify-notes-feat-049.md`, `docker-compose.ipfs.yml` |
| 050 | Live federation | Done | `verify-notes-feat-050.md`, `docker-compose.federation.yml` |
| 051 | Mobile beta M5 | Done | `verify-notes-feat-051.md`, host APK + CI iOS path |

## Operator dry-run (local only)

```bash
# TLS-shaped gRPC
./scripts/grpc_tls_smoke.sh

# Federation (≥2 nodes equivalent + optional compose)
./scripts/federation_live_smoke.sh

# IPFS Large-tier (optional Kubo)
./scripts/ipfs_live_smoke.sh

# Mobile chat against local node
./scripts/mobile_chat_smoke.sh

# Docker self-host building blocks (local)
# docker compose -f docker-compose.grpc-tls.yml up --build
# docker compose -f docker-compose.federation.yml up --build
# docker compose -f docker-compose.ipfs.yml up -d
```

Never point these compose files at public cloud as a production deploy in this FEAT.

## Checklists

### Launch checklist (Task 7.9)

See `_config/sprints/13_SPRINT_7_TASKS.md` Task 7.9 — boxes marked with evidence/waivers.

### Security

- Pack + runbook: Done (046)
- Real external sign-off: **human-owned** → [#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7) (waived for engineering readiness; blocks public marketing claims until closed)

### GDPR / FADP ops

- Engineering ops doc: `_config/gdpr-fadp-ops.md`
- Legal copy finalization: **human-owned** → [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8)

### Distribution

- Store upload: **explicitly Out** → [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9) (Roadmap 10.1)

## Capacity + instrumentation

`_config/capacity-instrumentation-plan.md` — targets toward ~1,000 beta users; no-PII metrics only.

## Explicit waivers (engineering Done)

| Item | Waiver |
|------|--------|
| External auditor sign-off | [#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7) — pack complete; engagement human-owned |
| Legal GDPR publication copy | [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8) — ops doc lands; counsel human-owned |
| Store distribution | [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9) — Out of 052 |
| 1,000 user acquisition | Out of FEAT by design |

## Public docs (FEAT-065)

- Static site (in-repo): [`docs/index.html`](../../docs/index.html)
- Self-host quickstart: [`docs/self-host-quickstart.md`](../../docs/self-host-quickstart.md)
- Human public hosting publish: **waived** → [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9)

## Related

- Deployment: `_config/deployment.md`
- Verify notes: `stages/03_verify/output/verify-notes-feat-052.md`

