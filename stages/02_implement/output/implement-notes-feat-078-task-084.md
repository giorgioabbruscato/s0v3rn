# Implement notes — TASK-084 (secure node defaults)

## Touched

- `server/config/default.toml` — loopback binds; federation off; `[http]` section
- `server/src/config.rs` — `HttpConfig`, public-bind fail-closed, federation default false
- `server/src/api/mod.rs` — CORS allow-list + security headers + body limit
- `server/src/api/secure_defaults_tests.rs` — 413 / evil Origin / allow-list
- Compose/docs/questionnaire/CHANGELOG/roadmap

## Verify

```bash
cargo test -p server
python3 scripts/validate_architecture.py && python3 scripts/check_documentation.py
```
