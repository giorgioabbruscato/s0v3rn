# Implement notes — TASK-083 (gRPC mTLS)

## Touched

- `server/src/grpc.rs` — mTLS `client_ca_root`, peer SAN/CN bind on `ReportNodeStatus`, reputation clamp, opaque internals
- `server/src/config.rs` — `client_ca_path`, loopback guard, env `SOVEREIGN_GRPC_TLS_CLIENT_CA`
- `server/config/default.toml` — loopback gRPC default + `client_ca_path`
- `server/src/main.rs` — load client CA when configured
- `scripts/gen_grpc_dev_certs.sh`, `docker-compose.grpc-tls.yml`, `scripts/grpc_tls_smoke.sh`
- Docs: TASK-083 Done, FEAT-048/078, deployment, roadmap, sprint 15, questionnaire, CHANGELOG

## Verify

```bash
cargo test -p server -- tls_tests
./scripts/grpc_tls_smoke.sh
python3 scripts/validate_architecture.py && python3 scripts/check_documentation.py
```
