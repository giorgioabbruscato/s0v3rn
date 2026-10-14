# Implement notes — TASK-109 (breach / retention / DPA)

## Code

- `server/src/db.rs`: schema v5; `cleanup_expired` GC for prekeys (7d), used OPKs (7d), swarm (7d), rate_limits (24h)
- Hourly job comment in `server/src/main.rs`

## Docs

- `_config/privacy/breach-notification-appendix.md` (PRIV-007)
- `_config/privacy/sub-processor-dpa-checklist.md` (PRIV-006)
- Updates: `gdpr-fadp-ops.md`, support triage, FEAT-063 pack, legal dry-run

## Verify

```bash
cargo test -p server retention_gc
./scripts/legal_pack_dry_run.sh
```
