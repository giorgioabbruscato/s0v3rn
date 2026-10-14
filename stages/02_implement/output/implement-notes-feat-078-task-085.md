# Implement notes — TASK-085 (federation peer auth)

## Touched

- `server/src/federation_auth.rs` — canonical signed messages
- `server/src/api/federation.rs` — allow-list handshake, 404 lookup, signed acks
- `server/src/federation_client.rs` — integrity verify, `redirect::Policy::none()`
- `server/config/federation-lab-node-*.toml`, `docker-compose.federation.yml`
- Docs / roadmap / questionnaire / CHANGELOG

## Verify

```bash
cargo test -p server
cargo test -p server --test federation_live
python3 scripts/validate_architecture.py && python3 scripts/check_documentation.py
```
