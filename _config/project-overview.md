# SovereignChat - Project Overview

## Vision

Build a privacy-first, self-hostable messaging platform that combines the best features of Signal (E2EE), Session (anonymous routing), and Matrix (federation) with GDPR and Swiss FADP compliance by design.

## Core Principles

1. **No PII Storage** - Users are cryptographic identities, not personal data
2. **Local-First Architecture** - All data stored locally, server is cache/relay only
3. **End-to-End Encryption** - No server can read message content
4. **Anonymous Routing** - Onion routing hides IP addresses and social graph
5. **Self-Hostable** - Anyone can run a node
6. **Open Source** - All code auditable (AGPLv3)

---



## Architecture Style



### Modular Monolith with Extractable Services

We build as a **monolith initially**, but with clear module boundaries that can be extracted as independent microservices when needed.

```
┌─────────────────────────────────────────────────────────┐
│              MODULAR MONOLITH ARCHITECTURE               │
├─────────────────────────────────────────────────────────┤
│                                                         │
│  ┌─────────────────────────────────────────────────┐   │
│  │           SERVER BINARY (Rust)                  │   │
│  │                                                 │   │
│  │  ┌─────────────┐  ┌─────────────┐              │   │
│  │  │   Module    │  │   Module    │              │   │
│  │  │  Message    │  │    Auth     │              │   │
│  │  │   Storage   │  │   Service   │              │   │
│  │  │             │  │             │              │   │
│  │  │ [Public API]│  │ [Public API]│              │   │
│  │  └──────┬──────┘  └──────┬──────┘              │   │
│  │         │                │                      │   │
│  │         └───────┬────────┘                     │   │
│  │                 │                              │   │
│  │         ┌───────▼────────┐                     │   │
│  │         │  Internal RPC  │  ← Chiamate locali  │   │
│  │         │  (Trait-based) │    (zero overhead)  │   │
│  │         └────────────────┘                     │   │
│  └─────────────────────────────────────────────────┘   │
│                                                         │
│  FUTURE: Extract to Microservices                       │
│  ┌─────────────┐  ┌─────────────┐                      │
│  │  Service A  │  │  Service B  │  ← gRPC/HTTP         │
│  │  (ex-Module)│  │  (ex-Module)│    (network overhead)│
│  └─────────────┘  └─────────────┘                      │
└─────────────────────────────────────────────────────────┘
```



### Why This Approach?


| Benefit               | Explanation                                             |
| --------------------- | ------------------------------------------------------- |
| **Simple Deploy**     | One Docker container per node (self-hosting friendly)   |
| **High Performance**  | Local function calls (no network overhead)              |
| **Future-Proof**      | Modules can become microservices without rewriting      |
| **Code Reuse**        | Each module is a Rust crate, reusable in other projects |
| **Team Friendly**     | 6-8 developers can manage modular monolith              |
| **Easy Debug**        | Single binary = single stack trace                      |
| **ACID Transactions** | Single database = no distributed transaction complexity |




### Module Boundaries

Each module **MUST** follow these rules:


| Rule                         | Requirement                                  | Example                                            |
| ---------------------------- | -------------------------------------------- | -------------------------------------------------- |
| **Trait-First**              | Define public Trait before implementation    | `pub trait MessageStorage { ... }`                 |
| **Independent Dependencies** | Each module has its own `Cargo.toml`         | No shared dependency hell                          |
| **No Circular Dependencies** | Modules cannot depend on each other directly | Use events/messages for cross-module communication |
| **Interface Communication**  | Modules communicate via Traits only          | Not direct struct access                           |
| **Testable in Isolation**    | Each module testable without others          | Mock Trait implementations                         |




### Project Structure

```
sovereignchat/
├── crates/                    # ← Reusable Libraries (Publishable)
│   ├── sovereign-crypto/      # ✅ Ed25519, X25519, X3DH, Ratchet
│   ├── sovereign-network/     # ✅ Onion routing, DHT, Swarm
│   ├── sovereign-protocol/    # ✅ Message protocol, serialization
│   ├── sovereign-storage/     # ✅ Encrypted SQLite, TTL management
│   └── sovereign-api/         # ✅ REST/gRPC traits & types
│
├── server/                    # ← Modular Monolith (Production Node)
│   ├── src/
│   │   ├── modules/
│   │   │   ├── messages/      # Message storage module
│   │   │   ├── identity/      # Identity & pre-key module
│   │   │   ├── swarm/         # Swarm coordination module
│   │   │   └── recovery/      # Recovery vault module
│   │   ├── api/               # REST layer (Axum)
│   │   ├── grpc/              # gRPC layer (Tonic)
│   │   └── main.rs            # Composition root
│   └── Cargo.toml             # Depends on crates/*
│
├── mobile/                    # ← Flutter Client
├── desktop/                   # ← Tauri Client
├── web/                       # ← React PWA (Emergency only)
└── tests/                     # ← Integration + E2E tests
```



### Extraction Criteria

A module should be extracted to a microservice when **ANY** of these conditions are met:


| Criterion                  | Threshold                                   | Action                       |
| -------------------------- | ------------------------------------------- | ---------------------------- |
| **Independent Scaling**    | Module needs 10x more resources than others | Extract to dedicated service |
| **Independent Deployment** | Different release cycle required            | Extract to dedicated service |
| **Code Size**              | Module exceeds 10,000 LOC                   | Consider extraction          |
| **External Reuse**         | Another project wants to use it standalone  | Extract + publish crate      |
| **Team Ownership**         | Different team owns the module              | Extract to dedicated service |




### Extraction Process (Minimal Changes)

```rust
// BEFORE (Monolith - Local Implementation)
// server/src/main.rs
use sovereign_storage::{MessageStorage, SqliteMessageStorage};

let storage: Box<dyn MessageStorage> = 
    Box::new(SqliteMessageStorage::new(&config.db_url).await);

// AFTER (Microservice - Remote gRPC Client)
// server/src/main.rs
use sovereign_storage::{MessageStorage, GrpcMessageStorageClient};

let storage: Box<dyn MessageStorage> = 
    Box::new(GrpcMessageStorageClient::connect("http://message-storage:8080").await);

// ✅ Rest of the code DOES NOT CHANGE!
```



### Reusability Strategy


| Crate                | Publishable | Reusable In                   | License |
| -------------------- | ----------- | ----------------------------- | ------- |
| `sovereign-crypto`   | ✅ crates.io | Any E2EE project              | AGPLv3  |
| `sovereign-network`  | ✅ crates.io | Any P2P project               | AGPLv3  |
| `sovereign-protocol` | ✅ crates.io | Any messaging project         | AGPLv3  |
| `sovereign-storage`  | ✅ crates.io | Any encrypted storage project | AGPLv3  |
| `sovereign-api`      | ✅ crates.io | Any API project               | AGPLv3  |


**Example: Reuse in Another Project**

```rust
// Project X (different messaging app)
// Cargo.toml
[dependencies]
sovereign-crypto = "0.1"
sovereign-protocol = "0.1"

// main.rs
use sovereign_crypto::{Identity, X3DH, DoubleRatchet};
use sovereign_protocol::Message;

// ✅ Reuse SovereignChat's battle-tested cryptography
let identity = Identity::generate();
let session = X3DH::initiate(&my_identity, &their_prekeys)?;
```

---



## Technology Stack


| Component   | Technology                     | Rationale                                  |
| ----------- | ------------------------------ | ------------------------------------------ |
| Crypto Core | Rust                           | Memory safety, performance, cross-platform |
| Mobile App  | Flutter                        | Single codebase, native performance        |
| Desktop App | Tauri + Rust                   | Small footprint, Rust integration          |
| Web Client  | React + WASM                   | Accessibility, but with security warnings  |
| Server      | Rust + Tokio                   | High performance, async                    |
| Database    | SQLite (SQLCipher)             | Local-first, encrypted                     |
| REST API    | Axum                           | Ergonomic, type-safe                       |
| gRPC        | Tonic                          | High performance, strongly typed           |
| Protocol    | Custom (X3DH + Double Ratchet) | Decentralized E2EE                         |


---



## Key Features



### Phase 1: Identity & Trust

- Ed25519/X25519 cryptographic identity
- 3-tier recovery cascade (Seed + Shamir + Cloud)
- Multi-channel identity verification (Emoji + QR + Audio)
- Adaptive Proof-of-Work anti-spam



### Phase 2: Network & Routing

- Onion routing (3-5 hops)
- Swarm-based storage (7 nodes, Reed-Solomon 7,4)
- Adaptive cover traffic (3 privacy modes)
- Multi-tier message delivery (Urgent/Standard/Stealth)



### Phase 3: Cryptography

- X3DH key exchange
- Double Ratchet for sessions
- Hierarchical group keys
- File encryption with erasure coding



### Phase 4: Server & Database

- "Dumb server" architecture (encrypted storage only)
- REST API for client-server
- gRPC for node-node communication
- Automatic TTL-based deletion



### Phase 5: Clients

- iOS/Android (Flutter + Rust FFI)
- Desktop (Tauri + Rust)
- Web (React + WASM, limited security)
- Multi-device sync with secure linking

---



## Compliance


| Regulation            | Implementation                          | Status                |
| --------------------- | --------------------------------------- | --------------------- |
| **GDPR** (EU)         | Data minimization, E2EE, auto-deletion  | 🟡 Engineering (counsel [#8] open) |
| **Swiss FADP**        | Swiss-hosted nodes, enhanced protection | 🟡 Engineering (counsel [#8] open) |
| **Privacy by Design** | Article 25 GDPR                         | 🟡 Core architecture; legal clearance pending [#8] |
| **Data Portability**  | Article 20 GDPR                         | 🟡 Client mnemonic/sealed backup; node export = opaque rows only ([TASK-105](tasks/TASK-105-dsar-erase-export-gdpr-claims.md)) |
| **Right to Erasure**  | Article 17 GDPR                         | 🟡 TTL + proof-of-possession DSAR erase ([TASK-105](tasks/TASK-105-dsar-erase-export-gdpr-claims.md)); counsel [#8] |


---



## Repository Structure (Final)

```
sovereignchat/
├── AGENTS.md                 # Cursor Layer 0 (ICM identity)
├── CONTEXT.md                # Cursor Layer 1 (stage routing)
├── .cursorrules              # Always-on Cursor stub
├── .cursor/rules/            # Always-on Cursor rules
├── _config/                  # Layer 3 stable reference + living FEAT/TASK/ADR
│   ├── project-overview.md   # this file
│   ├── architecture-decisions.md
│   ├── phases/
│   ├── sprints/
│   ├── features/
│   ├── tasks/
│   ├── adr/
│   └── templates/
├── stages/                   # ICM workflow (01_spec → 02_implement → 03_verify)
├── setup/                    # Session questionnaire
├── crates/                   # Reusable libraries
│   ├── sovereign-crypto/
│   ├── sovereign-network/
│   ├── sovereign-protocol/
│   ├── sovereign-storage/
│   └── sovereign-api/
├── server/                   # Production node (modular monolith)
├── mobile/                   # Flutter app
├── desktop/                  # Tauri app
├── web/                      # React PWA
├── tests/                    # Integration + E2E tests
├── scripts/                  # Architecture + documentation gates
├── .github/                  # CI/CD workflows
├── Cargo.toml                # Workspace root
└── README.md
```

---



## Success Criteria


| Criterion       | Metric                     | Target              |
| --------------- | -------------------------- | ------------------- |
| **Security**    | External audit findings    | 0 critical, <5 high |
| **Performance** | Message delivery latency   | <2s (p95)           |
| **Privacy**     | PII stored                 | Zero bytes          |
| **Reliability** | Node uptime                | >99%                |
| **Usability**   | App launch time            | <2s                 |
| **Adoption**    | Self-hosted nodes (Year 1) | 1,000+              |
| **Compliance**  | GDPR/FADP audit            | Pass                |




### Technical Success Criteria

- [ ] Messages E2EE with forward secrecy
- [ ] No IP address visible to message recipient
- [ ] Account recovery without central server
- [ ] Self-hostable node (Docker)
- [ ] Multi-device sync working
- [x] GDPR engineering features (DSAR erase/export-by-proof — TASK-105); legal clearance [#8]
- [ ] Modules reusable as independent crates
- [ ] Clear module boundaries (no circular dependencies)

---



## Development Principles


| Principle                | Description                             |
| ------------------------ | --------------------------------------- |
| **Privacy First**        | If in doubt, don't store it             |
| **Simple Deploy**        | One command to self-host                |
| **Test Everything**      | 80%+ unit test coverage minimum         |
| **Document Public APIs** | rustdoc for all public traits/functions |
| **Fail Secure**          | Errors never leak sensitive information |
| **Gradual Extraction**   | Extract modules only when necessary     |
| **Open Source**          | All code public and auditable           |


---



## Contact

Development team only. Legal/governance handled separately.

**Security Reports:** [security@sovereignchat.org](mailto:security@sovereignchat.org)  
**Issues:** [https://github.com/sovereignchat/server/issues](https://github.com/sovereignchat/server/issues)  
**Documentation:** [https://docs.sovereignchat.org](https://docs.sovereignchat.org)

```

```

