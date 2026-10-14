# Implement notes — TASK-086 (OpenAPI inventory)

## Artifacts

- `server/openapi.yaml` — 17 REST operations
- `scripts/check_openapi_routes.py` — Axum ↔ OpenAPI drift gate
- `_config/api-inventory.md` — operator table + not-shipped list

## Verify

```bash
python3 scripts/check_openapi_routes.py
./scripts/docs_site_dry_run.sh
```
