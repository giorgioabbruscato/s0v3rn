# Verify notes — FEAT-049 / TASK-049 (Live IPFS)

**Date:** 2026-10-14  
**Status:** Done

## Implementation

- `LiveIpfsClient` + `IpfsStore::{Stub,Live}` in `crates/sovereign-storage/src/ipfs.rs`
- Server config `[ipfs]` + `SOVEREIGN_IPFS_LIVE` / `SOVEREIGN_IPFS_API`; `Config::ipfs_store()`
- Compose: `docker-compose.ipfs.yml` (local Kubo only)
- Smoke: `scripts/ipfs_live_smoke.sh`
- Stub retained for offline unit tests; mock Kubo covers live client without daemon
- Logs: URL + byte length only — no ciphertext/PII bodies

## Tests

```text
cargo test -p sovereign-storage          → ok (incl. mock live client)
cargo test -p sovereign-storage --test live_ipfs → ok (SKIP if no Kubo)
cargo test -p server                     → 11 passed
```

Live daemon path (optional):

```bash
docker compose -f docker-compose.ipfs.yml up -d
./scripts/ipfs_live_smoke.sh
```

## Gates

- `python3 scripts/validate_architecture.py` — PASS
- `python3 scripts/check_documentation.py` — PASS

## Security

Ciphertext-only uploads; no public-cloud deploy; no secrets in notes.
