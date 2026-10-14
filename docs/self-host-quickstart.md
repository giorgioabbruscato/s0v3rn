# Self-host quickstart (FEAT-065)

Polished Docker path for **local / self-host lab**. Agents must not deploy to prod/staging cloud.

## Prerequisites

- Docker 20.10+ and Compose v2
- Repo checkout with Rust workspace (for smokes) or image-only lab

## Build

From repository root:

```bash
docker build -f server/Dockerfile -t sovereign-node:local .
```

## Compose overlays (this repo)

| File | Purpose |
|------|---------|
| `docker-compose.grpc-tls.yml` | TLS 1.3 gRPC lab (FEAT-048) |
| `docker-compose.federation.yml` | Multi-node federation lab (FEAT-050) |
| `docker-compose.ipfs.yml` | Kubo for Large-tier (FEAT-049) |

```bash
docker compose -f docker-compose.grpc-tls.yml up --build
./scripts/grpc_tls_smoke.sh
```

## Configuration

- Defaults: `server/config/default.toml` (loopback REST/gRPC; federation **off**; lab sample key only with `SOVEREIGN_LAB`)
- Env template: copy [`.env.example`](../.env.example) → `.env` (gitignored); placeholders only — `openssl rand -hex 32` for `SOVEREIGN_DB_KEY_HEX`
- Secrets via env: `SOVEREIGN_DB_KEY_HEX`, `SOVEREIGN_GRPC_TLS_*`, `SOVEREIGN_HTTP_TLS_TERMINATED`, `SOVEREIGN_HTTP_CORS_ORIGINS`, `SOVEREIGN_IPFS_*` (full list in `.env.example`)
- Public REST: terminate TLS at a reverse proxy + HSTS, then set `SOVEREIGN_HTTP_TLS_TERMINATED=true` (TASK-084). See `_config/deployment.md`.
- Lab Compose overlays embed sample keys under **LAB ONLY** banners — never reuse for production.
- Operator guide: `_config/deployment.md`
- GDPR ops: `_config/gdpr-fadp-ops.md`

## Verify

```bash
curl -sS http://127.0.0.1:8443/health
./scripts/docs_site_dry_run.sh
```

## Static docs site

```bash
python3 -m http.server -d docs 8080
# open http://127.0.0.1:8080/
```

## Human publish

Public hosting of `docs/` (GitHub Pages / other) is **human-owned** → [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9). In-repo static path satisfies engineering Done.
