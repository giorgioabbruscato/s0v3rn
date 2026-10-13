# Verify notes — FEAT-048 / TASK-048 (gRPC TLS 1.3)

**Date:** 2026-10-14  
**Status:** Done

## Implementation

- tonic `tls` + `channel` features; `ServerTlsConfig` / `Identity::from_pem`
- Config: `[node.grpc_tls]` + `SOVEREIGN_GRPC_TLS_*`; `require=true` refuses missing PEMs
- Compose: `docker-compose.grpc-tls.yml`
- Scripts: `scripts/gen_grpc_dev_certs.sh`, `scripts/grpc_tls_smoke.sh`
- Cleartext only when TLS not required (dev); not recommended for public binds

## Smoke evidence

```text
cargo test -p server grpc::tls_tests::tls_handshake_and_rpc_smoke → ok
cargo test -p server → 10 passed
```

## Gates

- `python3 scripts/validate_architecture.py` — run at close
- `python3 scripts/check_documentation.py` — run at close

## Security

No private keys committed (`server/certs/` gitignored). Checklist TLS 1.3 item checked in `_config/deployment.md`.
