# SovereignChat Deployment Guide

## Prerequisites

- Docker 20.10+
- Docker Compose 2.0+
- Linux server (Ubuntu 22.04 recommended)
- Public IP address
- Domain name (optional, for TLS)
- 8GB RAM minimum (16GB recommended)
- 100GB SSD storage minimum

## Quick Start (self-host / lab)

Polished FEAT-065 path: [`docs/self-host-quickstart.md`](../docs/self-host-quickstart.md) and the static docs site under `docs/`.  
**Config model:** TOML (`server/config/default.toml`) + optional `SOVEREIGN_*` env (TASK-110). There is **no** root `docker-compose.yml` production stack and **no** legacy node private-key / `generate-keys` CLI in this repo.

### Step 1: Clone
```bash
git clone https://github.com/giorgioabbruscato/s0v3rn.git
cd s0v3rn
```

### Step 2: Environment file (placeholders only)
```bash
cp .env.example .env
# Set SOVEREIGN_DB_KEY_HEX=$(openssl rand -hex 32) for non-lab
# Leave SOVEREIGN_LAB unset/false on any reachable host
# Enable SOVEREIGN_CAPABILITY_AUTH_REQUIRE=true for non-lab
```

`.env` is gitignored; `.env.example` is tracked (TASK-104). Never paste real keys into docs or Compose without a **LAB ONLY** banner.

### Step 3: Local lab Compose (optional overlays)

| File | Purpose |
|------|---------|
| `docker-compose.grpc-tls.yml` | gRPC mTLS lab (FEAT-048) — **LAB ONLY** sample DB key |
| `docker-compose.federation.yml` | Multi-node federation lab (FEAT-050) — **LAB ONLY** |
| `docker-compose.ipfs.yml` | Local Kubo for Large-tier (FEAT-049) |

```bash
docker build -f server/Dockerfile -t sovereign-node:local .
docker compose -f docker-compose.grpc-tls.yml up --build
./scripts/grpc_tls_smoke.sh
curl -sS http://127.0.0.1:8443/health
```

### Step 4: Non-lab / internet-facing (operator-owned)

1. Unique `SOVEREIGN_DB_KEY_HEX` (not the lab samples in `default.toml`).
2. Loopback bind **or** reverse-proxy TLS + `SOVEREIGN_HTTP_TLS_TERMINATED=true` (TASK-084).
3. gRPC mTLS off-loopback: `SOVEREIGN_GRPC_TLS_REQUIRE=true` + cert/key/client CA (TASK-083).
4. Capability auth on: `SOVEREIGN_CAPABILITY_AUTH_REQUIRE=true` (TASK-078).
5. Federation off until `peer_keys` + signing key enrolled (TASK-085).
6. Do **not** copy lab Compose `SOVEREIGN_DB_KEY_HEX` / `SOVEREIGN_LAB=true` into production.

## Configuration Options (`SOVEREIGN_*`)

Primary knobs live in TOML; env overrides at load time (`Config::load`). Full placeholder list: [`.env.example`](../.env.example).

| Variable | Default | Description |
|----------|---------|-------------|
| `SOVEREIGN_DB_KEY_HEX` | (from TOML) | 32-byte hex SQLCipher key for `data_dir/node.db` (FEAT-047). **Required unique value for non-lab** (TASK-104); never log. |
| `SOVEREIGN_LAB` | `false` | When `true` / `1`, allows documented sample lab DB keys (local Compose/smoke only). Non-lab refuses sample keys (SC-HIGH-003). |
| `SOVEREIGN_NODE_ID` | auto-generate | Opaque node id string (not an Ed25519 private key). |
| `SOVEREIGN_BIND_ADDRESS` | `127.0.0.1:8443` (TOML) | REST listen address |
| `SOVEREIGN_GRPC_ADDRESS` | `127.0.0.1:8444` (TOML) | gRPC listen address |
| `SOVEREIGN_CAPABILITY_AUTH_REQUIRE` | `false` (lab default) | When `true`, REST `/api/v1/*` and `/federation/v1/*` require Ed25519 capability headers (TASK-078). Non-lab must enable (fail-closed). |
| `SOVEREIGN_DATA_DIR` | (from TOML) | Directory containing encrypted `node.db` |
| `SOVEREIGN_GRPC_TLS_REQUIRE` | `false` | When `true`, refuse start without cert/key **and** client CA (mTLS; FEAT-048 / TASK-083) |
| `SOVEREIGN_GRPC_TLS_CERT` | (empty) | Path to gRPC server certificate PEM |
| `SOVEREIGN_GRPC_TLS_KEY` | (empty) | Path to gRPC server private key PEM (never log) |
| `SOVEREIGN_GRPC_TLS_CLIENT_CA` | (empty) | Pinned client CA PEM for mutual TLS (TASK-083) |
| `SOVEREIGN_HTTP_TLS_TERMINATED` | `false` | When `true`, operator asserts reverse-proxy TLS+HSTS for REST (TASK-084). Required for non-lab non-loopback REST binds. |
| `SOVEREIGN_HTTP_CORS_ORIGINS` | (empty) | Comma-separated CORS allow-list; empty = no browser ACAO (never mirrors Origin) |
| `SOVEREIGN_FEDERATION_ENABLED` | `false` | Federation endpoints/outbound (default off; enable only with enrolled `peer_keys` + signing key) |
| `SOVEREIGN_FEDERATION_PEERS` | (empty) | Comma-separated peer base URLs |
| `SOVEREIGN_FEDERATION_SIGNING_KEY_HEX` | (empty) | 32-byte hex master entropy for federation Ed25519 signing (TASK-085); never log |
| `SOVEREIGN_IPFS_LIVE` | `false` | When `true`, Large-tier uses live Kubo HTTP API (FEAT-049) |
| `SOVEREIGN_IPFS_API` | `http://127.0.0.1:5001` | Kubo API base URL (local/compose only; not a public-cloud sole path) |
| `RUST_LOG` | (unset) | Tracing filter; use `sovereign_node::access` for audit lines (no bodies/tokens) |

### Database encryption (FEAT-047 / ADR-002)

- Production opens **SQLCipher-encrypted** SQLite only (`PRAGMA key`); no silent plaintext fallback.
- Column AEAD may still wrap selected blobs (defense in depth).
- Soft-gap (plaintext) DBs: one-way migrate with `Db::migrate_from_plaintext` (see server docs / verify-notes-feat-047).
- Rotate by creating a new encrypted DB under a new key and migrating offline; keep the key in a secret mount/env, not in git.

### Secure defaults / REST reverse-proxy TLS (TASK-084 / SC-HIGH-004)

- Defaults: `bind_address` / `grpc_address` = `127.0.0.1`; `federation.enabled = false`; lab sample DB key refused outside `SOVEREIGN_LAB`.
- **REST has no in-process HTTPS.** For a reachable non-lab bind, terminate TLS at a reverse proxy and set `http.tls_terminated = true` (or `SOVEREIGN_HTTP_TLS_TERMINATED=1`). Configure **HSTS** on the proxy (`Strict-Transport-Security`).
- Example edge (lab sketch — not applied by agents):

```nginx
# TLS + HSTS at the edge; proxy_pass to 127.0.0.1:8443
add_header Strict-Transport-Security "max-age=31536000; includeSubDomains" always;
proxy_pass http://127.0.0.1:8443;
```

- Non-lab `0.0.0.0` REST without `tls_terminated` → **refuse start**.
- Non-lab off-loopback gRPC without `grpc_tls.require=true` → **refuse start**.
- CORS: set `http.cors_origins` / `SOVEREIGN_HTTP_CORS_ORIGINS` explicitly; evil `Origin` is never reflected.
- Baseline response headers from the node: `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy: no-referrer`, `Cache-Control: no-store`.
- `GET /health` remains minimal status-only (unauthenticated).

### Abuse controls (TASK-082 / SC-HIGH-005)

- Config `[abuse]` / defaults in `server/config/default.toml`: per-route rates, `pow_required`, TTL/ciphertext/body caps, push max/TTL.
- Message store requires `pow_nonce` + `pow_difficulty` (challenge = SHA-256 of `message_id|swarm_id|ciphertext_hex`).
- Exceed rate → `429`; push over capacity → `507`; oversize ciphertext → `413`.
- Access audit: `RUST_LOG` target `sovereign_node::access` (route, outcome, peer fingerprint only — never bodies/tokens).
- **Push (TASK-106 / SC-HIGH-002):** `POST /api/v1/devices/push` requires Ed25519 `PUSH-REG|…` signature by `owner_public_id`; foreign overwrite → `403`; `DELETE` unregister with `PUSH-UNREG|…`; DSAR erase also clears owner devices.

### DSAR erase / export (TASK-105 / SC-HIGH-007–009)

- `POST /api/v1/dsar/erase` — capability must match `sovereign_id`; removes messages (by owner), prekeys, used OPKs, swarm, push regs.
- `GET /api/v1/dsar/export` — node-held opaque rows for the caller only.

### Privacy ops — breach / retention / DPA (TASK-109 / PRIV-006–008)

- Breach Art. 33/34 (72h): [`privacy/breach-notification-appendix.md`](privacy/breach-notification-appendix.md); linked from support triage.
- Retention GC (hourly with message/vault TTL): SPK/prekeys **7d**, used OPKs **7d**, swarm **7d**, rate_limits **24h** — see [`gdpr-fadp-ops.md`](gdpr-fadp-ops.md).
- Before live FCM/APNs or project-hosted beta: [`privacy/sub-processor-dpa-checklist.md`](privacy/sub-processor-dpa-checklist.md). Counsel [#8] for binding terms.
- Full Art. 15/20 portability = client mnemonic/sealed backup. Runbook: `_config/privacy/dsar-operator-runbook.md`. Counsel [#8] for marketing.

### Prekey upload identity signature (TASK-081 / SC-CRIT-002)

- `POST /api/v1/prekeys/upload` requires `signature` (hex Ed25519) over `UPLOAD|{sovereign_id}|{sha256(bundle_json)}|{consume_opk_id|-}`.
- Bundle `identity_key` (32-byte hex) must match the verifying key embedded in `sovereign_id` (`Sov_…`).
- Forged/missing signature → `401`. `consume_opk_id` is applied only after signature verifies.
- Clients still verify SPK signatures locally (`verify_signatures`).

### Message object authorization (TASK-080 / SC-CRIT-001)

- Store requires capability proof and `owner_public_id` matching the caller; persists `owner_id`.
- `GET /api/v1/messages/by-swarm/{swarm_id}` returns only that owner's rows (foreign → `404`, no ciphertext).
- `DELETE /api/v1/messages/{message_id}` JSON `{ "deletion_signature": "<hex>" }` over `DELETE|{message_id}` by owner key.
- Retrieve/delete always require a verified capability bound to `owner_id`. Lab `require=false` may omit the envelope on store only (owner_public_id still required).

### Recovery vault guardian auth (TASK-079 / SC-CRIT-003)

- Create: `POST /api/v1/recovery/vault` with `guardian_token` (≥16 chars); server stores SHA-256 only.
- Retrieve: `GET /api/v1/recovery/vault/{vault_id}` with header `X-Sovereign-Guardian-Token`; missing/wrong → `401`; success is single-take.
- Duplicate `vault_id` → `409`. Short client ids are replaced with a server-minted 128-bit hex id.
- Never log guardian tokens or fragment plaintext.

### REST inventory / OpenAPI (TASK-086 / FEAT-078)

- Machine inventory: [`../server/openapi.yaml`](../server/openapi.yaml)
- Operator table: [`api-inventory.md`](api-inventory.md)
- Drift gate (local/CI): `python3 scripts/check_openapi_routes.py`
- Live message retrieve path is `GET /api/v1/messages/by-swarm/{swarm_id}` (not Phase-4’s historical `{swarm_id}`-only path).
- No GraphQL, webhooks, or published `sovereign-api` crate.

### Capability auth (TASK-078 / FEAT-078 / ADR §4.3)

- Sensitive REST routes require headers: `X-Sovereign-Capability-Id`, `X-Sovereign-Timestamp`, `X-Sovereign-Nonce`, `X-Sovereign-Signature`.
- Canonical signed bytes: `METHOD|path|body_sha256_hex|timestamp|nonce` (Ed25519 over identity key embedded in `Sov_…` id).
- `POST /api/v1/swarm/rotate` additionally requires capability id == `sovereign_id` in the body.
- `GET /health` remains unauthenticated.
- Non-lab profiles refuse start unless `node.capability_auth.require=true` (or `SOVEREIGN_CAPABILITY_AUTH_REQUIRE=1`).

### Security scan gates (TASK-108 / FEAT-079 / SC-MED-008)

- Local / verify-stage (required when GitHub Actions are disabled for the private repo):

```bash
./scripts/security_scans.sh
```

- Gates: `cargo audit` (fail on vulnerabilities), `npm audit --omit=dev --audit-level=high` in `web/` and `desktop/`, `gitleaks detect` with `.gitleaks.toml` allowlists for documented lab fixtures only.
- Workflow: `.github/workflows/security-scans.yml` (PR + push to default branch + `workflow_dispatch`); third-party Actions pinned to full commit SHAs.
- Allowlist / baseline refresh: [`security-scans.md`](security-scans.md). Operator follow-up when public: enable GitHub Secret Scanning + push protection.

### Lab sample key refusal (TASK-104 / FEAT-079 / SC-HIGH-003)

- Documented sample keys in `server/config/default.toml` and federation Compose (`01234567…abcdef`, `fedcba98…3210`) are **public lab fixtures**.
- Non-lab profiles (`node.lab = false` / unset `SOVEREIGN_LAB`) **refuse to start** if `db_key_hex` matches those fixtures; set a unique `SOVEREIGN_DB_KEY_HEX`.
- Lab Compose overlays set `SOVEREIGN_LAB=true` and are labeled **LAB ONLY** — not for public/internet-facing binds.
- If a lab key was ever used on a reachable host: **rotate** (new encrypted DB + offline migrate); treat the old key as compromised.
- Root `.gitignore` ignores `.env` / `.env.*` while keeping `.env.example` trackable.

### gRPC TLS 1.3 + mTLS (FEAT-048 / TASK-083)

**Primary production path:** tonic-native TLS (rustls) on `:8444` with **mutual TLS** — set `grpc_tls.require = true` (or `SOVEREIGN_GRPC_TLS_REQUIRE=true`) and mount server cert/key **plus** pinned client CA (`client_ca_path` / `SOVEREIGN_GRPC_TLS_CLIENT_CA`).

```bash
./scripts/gen_grpc_dev_certs.sh          # lab CA + server + client PEMs (not for prod)
docker compose -f docker-compose.grpc-tls.yml up --build
./scripts/grpc_tls_smoke.sh              # cargo TLS + mTLS handshake/RPC
# optional probe: openssl s_client -connect 127.0.0.1:8444 -tls1_3 </dev/null
```

- Peer enrollment: issue client certs from the pinned CA; set SAN DNS (or CN) to the peer `node_id` used in `ReportNodeStatus`.
- Spoofed `node_id` that does not match the client cert → `PERMISSION_DENIED`.
- Non-lab cleartext / TLS-without-client-CA must bind loopback (`127.0.0.1` / `::1`); lab Compose may use non-loopback for local smoke only.
- Do **not** expose cleartext gRPC on public interfaces.
- Sidecar reverse-proxy TLS is an acceptable alternate topology; this repo ships tonic-native mTLS as the supported default.
- Rotate certs by replacing PEMs and restarting the node; never commit production private keys.
- Evidence: `stages/03_verify/output/verify-notes-feat-048.md`; TASK-083 tests in `server/src/grpc.rs`

### Live IPFS / Kubo (FEAT-049)

Large-tier ciphertext uses a configurable Kubo HTTP API peer. Default is the in-memory **stub** (`ipfs.live = false`). For local proof:

```bash
docker compose -f docker-compose.ipfs.yml up -d
export SOVEREIGN_IPFS_LIVE=true SOVEREIGN_IPFS_API=http://127.0.0.1:5001
./scripts/ipfs_live_smoke.sh
# or: cargo test -p sovereign-storage --test live_ipfs -- --nocapture
```

- Upload **E2EE ciphertext only**; logs must not include payload bytes or PII.
- App-level TTL still applies via unpin/`delete`; Kubo pin TTL gaps are documented in verify-notes.
- Evidence: `stages/03_verify/output/verify-notes-feat-049.md`

### M6 launch readiness (FEAT-052)

Engineering readiness pack (local only; no cloud prod / store upload):

- Pack: `_config/m6-launch-readiness-pack.md`
- GDPR/FADP ops: `_config/gdpr-fadp-ops.md`
- Capacity plan: `_config/capacity-instrumentation-plan.md`
- Evidence: `stages/03_verify/output/verify-notes-feat-052.md`
- Human-owned: security sign-off [#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7), legal copy [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8), stores [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9)

### Live multi-node federation (FEAT-050 / TASK-085)

Outbound peer URLs (`http://` or `https://`) via `[federation].peers` / `SOVEREIGN_FEDERATION_PEERS`. **Peer auth (TASK-085):** enroll each peer under `[federation.peer_keys]` (node_id → Ed25519 verifying key), map URLs in `[federation.peer_node_ids]`, and set `signing_key_hex` / `SOVEREIGN_FEDERATION_SIGNING_KEY_HEX`. Random `peer_server` → `403`; unknown lookup → `404`; outbound client rejects unsigned/tampered JSON and does not follow redirects.

Automated proof does not require Docker:

```bash
./scripts/federation_live_smoke.sh
# or: cargo test -p server --test federation_live -- --nocapture
```

Optional compose (≥2 containers, local only) uses lab configs with fixture keys:

```bash
docker compose -f docker-compose.federation.yml up --build -d
# node-a :18443  node-b :28443 — configs: server/config/federation-lab-node-*.toml
```

- TLS-aware: prefer `https://` peer bases (reqwest/rustls). Pair with FEAT-048 for gRPC TLS PEMs.
- Logs: federation target is `sovereign_node::federation` — URLs and byte lengths only; never ciphertext or sovereign IDs at info.
- Evidence: `stages/03_verify/output/verify-notes-feat-050.md`

## Monitoring

This repository does **not** ship a bundled Prometheus/Grafana Compose stack. Operators may scrape their own metrics/exporters; do not assume default Grafana `admin` passwords from this guide.

Useful local signals:

- `GET /health` — minimal status
- `RUST_LOG=…,sovereign_node::access=info` — structured access audit (TASK-082; no bodies/tokens)
- Compose logs: `docker compose -f docker-compose.grpc-tls.yml logs -f`

## Maintenance

### Backup Database
```bash
# Encrypted node.db — back up the file and store SOVEREIGN_DB_KEY_HEX offline separately.
# Example against the grpc-tls lab service (adjust overlay/service as needed):
docker compose -f docker-compose.grpc-tls.yml exec sovereign-node \
  tar -czf /tmp/db-$(date +%Y%m%d).tar.gz /var/lib/sovereignchat
```

### Update Node
```bash
docker compose -f docker-compose.grpc-tls.yml pull   # if using a registry image
docker compose -f docker-compose.grpc-tls.yml up -d --build --force-recreate
```

### Rotate SQLCipher DB key
There is no `rotate-keys` image command in-repo. Create a new encrypted DB under a new `SOVEREIGN_DB_KEY_HEX`, migrate offline (`Db::migrate_from_plaintext` only for soft-gap plaintext), and retire the old key (FEAT-047). Rotate gRPC PEMs by replacing cert/key/CA paths and restarting.

## Troubleshooting

| Issue | Solution |
|-------|----------|
| Node won't start | Check logs; refuse messages often cite missing `SOVEREIGN_DB_KEY_HEX`, TLS, or capability auth |
| Sample DB key refused | Non-lab profile — set a unique key or use lab Compose with `SOVEREIGN_LAB=true` only locally |
| Database corruption | Restore encrypted backup + key; do not commit keys |
| TLS certificate expired | Renew PEMs / reverse-proxy certs; restart node |

## Security Checklist

- [ ] Firewall configured (expose only intentional REST/gRPC ports behind TLS)
- [x] TLS 1.3 enabled — gRPC tonic-native TLS (FEAT-048); smoke `scripts/grpc_tls_smoke.sh` / verify-notes-feat-048
- [ ] Unique `SOVEREIGN_DB_KEY_HEX` backed up offline (never lab samples on reachable hosts)
- [ ] Regular security updates applied
- [x] Dependency + secret scan gates — `./scripts/security_scans.sh` / TASK-108 (SC-MED-008)
- [x] `.env.example` / deployment docs aligned — TASK-110 (Secrets P1 docs)
- [ ] Operator monitoring/alerts configured (bring-your-own; not bundled)
- [ ] Backup tested (restore procedure verified)

## Support

- Documentation: https://docs.sovereignchat.org
- Issues: https://github.com/sovereignchat/server/issues
- Security reports: security@sovereignchat.org