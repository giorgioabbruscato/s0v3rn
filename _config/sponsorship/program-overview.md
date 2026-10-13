# Node sponsorship / adoption program (FEAT-064)

**Goal:** grow self-hosted / sponsored nodes without collecting PII and without automated outreach from this repo.

## Program summary

Sponsors underwrite bandwidth/storage for community `sovereign-node` operators who agree to:

- No plaintext logging; follow `_config/gdpr-fadp-ops.md`
- Publish an operator privacy notice if the node is public
- Prefer EU/CH regions when serving those users
- Run TLS for gRPC (FEAT-048) and keep software updated

## Materials index

| Artifact | Path |
|----------|------|
| Operator onboarding checklist | `_config/sponsorship/operator-onboarding-checklist.md` |
| Success metrics (no PII) | `_config/sponsorship/success-metrics.md` |
| Dry-run | `scripts/sponsorship_pack_dry_run.sh` |

## Human-owned outreach

Recruiting sponsors/operators is **human ops** — not agent/CI automation. Track alongside beta distribution: [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9).

## Non-goals

- Prod/staging cloud deploy from this pack
- Central registry of operator emails in git
- Guaranteed SLA beyond best-effort community nodes
