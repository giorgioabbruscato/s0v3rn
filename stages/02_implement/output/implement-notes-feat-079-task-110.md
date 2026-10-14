# Implement notes — TASK-110 (env / deployment docs)

## Changes

- Added `.env.example` (`SOVEREIGN_*` placeholders; no lab sample keys)
- Rewrote `_config/deployment.md` Quick Start / config table / monitoring / maintenance
- Linked from `README.md`, `docs/self-host-quickstart.md`
- `scripts/docs_site_dry_run.sh` asserts alignment

## Verify

```bash
./scripts/docs_site_dry_run.sh
test -f .env.example
! grep -E 'NODE_PRIVATE_KEY|Default credentials: admin' _config/deployment.md
```
