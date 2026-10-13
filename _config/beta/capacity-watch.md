# Capacity watch vs Sprint 8 baselines (FEAT-062)

Compares operator watch thresholds to FEAT-053 local harness baselines (`stages/03_verify/output/network-load-baseline.md`).

## Sprint 8 baseline (local harness — not cloud)

| Signal | Baseline |
|--------|----------|
| 3-hop onion p50 | ~5.8 ms |
| 3-hop onion p95 | ~6.5 ms |
| Swarm reassignment recovery | ~6.2 ms |
| Failures in 200 samples | 0 |

## Watch thresholds (beta ops)

| Signal | Watch | Action |
|--------|-------|--------|
| Node REST/gRPC p95 | > 2s user-facing (roadmap usability) | Investigate; run FEAT-053 harness locally; tune swarm |
| Disk growth | TTL cleanup lagging plan (`capacity-instrumentation-plan.md`) | Lower TTLs; expand volume |
| Active connections | Approaching `MAX_CONNECTIONS` | Shed invites; add node |
| Federation error rate | Sustained spike | Quarantine peer |
| IPFS put/get errors | Sustained spike | Check Kubo; fall back Small/Medium tiers |

## How to watch (local / self-host)

- Prefer node `/health` + operator metrics (no PII labels).
- Re-run `./scripts/` smokes after config changes — never against prod cloud from agents.
- Fill weekly aggregates in `cohort-health-report-template.md`.

## Related

- `_config/capacity-instrumentation-plan.md`
- FEAT-053 / FEAT-054 battery notes for cover-traffic tradeoffs
