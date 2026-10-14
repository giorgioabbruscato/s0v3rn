# SovereignChat

**Privacy-first, self-hostable messenger** — end-to-end encryption, anonymous onion routing, no PII by design, local-first storage, and GDPR / Swiss FADP alignment. Licensed **AGPL-3.0**.

Think Signal-grade E2EE, Session-style anonymous routing, and Matrix-style federation — built so anyone can run a node and audit the code.

| | |
|---|---|
| **Status** | Engineering roadmap through Sprint 10 is implemented in-repo (clients, node, crypto, federation lab paths). Store upload, live beta recruit, and external auditor/legal sign-off remain human-owned. |
| **Docs site** | [`docs/`](docs/) — architecture, threat model, self-host |
| **Deep specs** | [`_config/project-overview.md`](_config/project-overview.md) · [`_config/architecture-decisions.md`](_config/architecture-decisions.md) |

---

## Why SovereignChat?

| Principle | What it means |
|-----------|----------------|
| **No PII storage** | Users are cryptographic identities (`Sov_…`), not emails or phone numbers |
| **Local-first** | Secrets and message plaintext live on the device; the node is cache / relay only |
| **E2EE everywhere** | X3DH + Double Ratchet; servers never see plaintext |
| **Anonymous routing** | Fixed-size 3-hop onion packets hide IP and social graph metadata |
| **Self-hostable** | One Docker-friendly Rust node; federation between peers |
| **Open & auditable** | AGPLv3; crypto stays in Rust (never in Dart / JS) |

---

## Features (high level)

- **Identity & recovery** — Ed25519 / X25519 identities, PIN-sealed keystore, BIP-39 mnemonics, Shamir guardian shares, 24h recovery vault
- **Trust** — Safety numbers (emoji + checksum), QR / camera verification, PoW anti-spam for strangers
- **Messaging** — Sealed sessions, groups (hierarchical MGK), file tiers with AES-GCM + Reed–Solomon, cover traffic modes
- **Network** — Onion routing, hash-based 7-node swarms, TTL message store, multi-node federation, optional live IPFS for large files
- **Node** — Axum REST + Tonic gRPC (TLS 1.3), SQLite + SQLCipher at rest
- **Clients** — Flutter mobile (Rust FFI), Tauri desktop, emergency-only React + WASM web (with mandatory security warnings)
- **Sync & hardening** — Multi-device QR+ECDH pairing, biometric / integrity gates (with documented device-lab soft gaps)

Full feature/task history: [`CHANGELOG.md`](CHANGELOG.md) · roadmap: [`_config/phases/06_IMPLEMENTATION_ROADMAP.md`](_config/phases/06_IMPLEMENTATION_ROADMAP.md)

---

## Architecture at a glance

```text
┌──────────────┐  ┌──────────────┐  ┌────────────────────┐
│ Flutter      │  │ Tauri        │  │ React + WASM       │
│ mobile       │  │ desktop      │  │ (emergency only)   │
└──────┬───────┘  └──────┬───────┘  └─────────┬──────────┘
       │                 │                    │
       └────────────┬────┴────────────────────┘
                    │  REST / local node
           ┌────────▼────────┐
           │  sovereign-node │  ← modular monolith (Rust)
           │  Axum + Tonic   │
           │  SQLCipher DB   │
           └────────┬────────┘
                    │  gRPC / federation / IPFS (optional)
           ┌────────▼────────┐
           │ crates/*        │  crypto · network · protocol · storage · wasm
           └─────────────────┘
```

| Layer | Stack |
|-------|--------|
| Crypto / node | Rust, Tokio, Axum, Tonic, SQLite + SQLCipher |
| Mobile | Flutter + Rust FFI (**no** Dart cryptography) |
| Desktop | Tauri + Rust |
| Web | React + `sovereign-wasm` (emergency use only) |
| Crates | `sovereign-crypto`, `sovereign-network`, `sovereign-protocol`, `sovereign-storage`, `sovereign-wasm` |

---

## Repository layout

```text
crates/          Reusable Rust libraries
server/          Production node binary + Dockerfile
mobile/          Flutter client
desktop/         Tauri client
web/             Emergency React + WASM client
docs/            Public static docs (architecture, threat model, self-host)
scripts/         Smokes, coverage, architecture/doc gates
_config/         Living specs (FEAT/TASK/ADR), security, deployment
stages/          ICM agent workflow (spec → implement → verify)
```

---

## Quick start

### Browse the docs (no build)

```bash
python3 -m http.server -d docs 8080
# open http://127.0.0.1:8080/
```

Or open [`docs/index.html`](docs/index.html) and [`docs/self-host-quickstart.md`](docs/self-host-quickstart.md).

### Self-host lab (Docker)

```bash
# Build the node image
docker build -f server/Dockerfile -t sovereign-node:local .

# TLS gRPC lab
docker compose -f docker-compose.grpc-tls.yml up --build

# Optional overlays
# docker compose -f docker-compose.federation.yml up --build
# docker compose -f docker-compose.ipfs.yml up -d

curl -sS http://127.0.0.1:8443/health
```

Operator detail: [`_config/deployment.md`](_config/deployment.md) · Env template: [`.env.example`](.env.example) · GDPR ops: [`_config/gdpr-fadp-ops.md`](_config/gdpr-fadp-ops.md)

> **Note:** Compose overlays are for **local / lab** use (`SOVEREIGN_LAB`). Do not treat sample keys in `server/config/default.toml` or lab Compose as production secrets. Non-lab: set a unique `SOVEREIGN_DB_KEY_HEX` from `.env.example`.

### Develop from source

**Prerequisites:** Rust stable (edition 2021 workspace), and for clients Flutter 3.x / Node as needed.

```bash
# Workspace unit tests
cargo test

# Architecture + documentation gates
python3 scripts/validate_architecture.py
python3 scripts/check_documentation.py

# Coverage (CI / pre-release; slow)
bash scripts/check_coverage.sh
```

Client entry points:

| Client | Guide |
|--------|--------|
| Mobile | [`mobile/README.md`](mobile/README.md) |
| Desktop | [`desktop/README.md`](desktop/README.md) |
| Web (emergency) | [`web/README.md`](web/README.md) |

---

## Security & compliance

- Cryptography is implemented **only in Rust** (and WASM bindings derived from it).
- Message content is end-to-end encrypted; the node stores sealed blobs with TTL.
- Threat model and architecture pages live under [`docs/`](docs/).
- GDPR / FADP packs and processing records are under `_config/` (engineering Done; **legal counsel sign-off** is human-owned — see open issues).
- External security audit hire / findings sign-off is human-owned (scope packs are in-repo).

This software is provided for research, self-hosting, and contribution. Production store distribution and live user acquisition are out of automated CI scope.

---

## Contributing

Humans and Cursor agents follow the same ICM workflow:

1. [`AGENTS.md`](AGENTS.md) — project identity for agents  
2. [`CONTEXT.md`](CONTEXT.md) — choose `01_spec` → `02_implement` → `03_verify`  
3. [`DEVELOPMENT_WORKFLOW.md`](DEVELOPMENT_WORKFLOW.md) — day-to-day loop  
4. [`CONTRIBUTING_AI.md`](CONTRIBUTING_AI.md) — agent-oriented contributing rules  

**Rules of thumb:** TDD for production code; no PII in logs; promote FEAT/TASK/ADR into `_config/` before treating drafts as authoritative; cite `FEAT-XXX` / `TASK-XXX` in the changelog.

---

## Roadmap & status

Implementation checklist: [`_config/phases/06_IMPLEMENTATION_ROADMAP.md`](_config/phases/06_IMPLEMENTATION_ROADMAP.md)

Sprint **7–10** engineering checkboxes are closed in-repo. Remaining human-owned work (examples): external auditor engagement, legal counsel sign-off, App Store / Play upload, beta cohort recruit — tracked via GitHub issues linked from the roadmap.

---

## License

**AGPL-3.0-only** — see [`LICENSE`](LICENSE) and the workspace `license` field in `Cargo.toml`.

If you run a modified network service based on this code, the AGPL requires you to offer corresponding source to users of that service.

---

## Links

- Repository: [github.com/giorgioabbruscato/s0v3rn](https://github.com/giorgioabbruscato/s0v3rn)
- Changelog: [`CHANGELOG.md`](CHANGELOG.md)
- Public docs: [`docs/`](docs/)
- Project overview (detailed): [`_config/project-overview.md`](_config/project-overview.md)
