# Architecture (Layer 3)

Canonical layout: `crates/sovereign-*` + `server/` (not `core/crypto/`).

## Stack

- **Crypto / server:** Rust (Tokio, Axum REST, Tonic gRPC, SQLite+SQLCipher)
- **Mobile:** Flutter + Rust FFI
- **Desktop:** Tauri + Rust
- **Web:** React + WASM (emergency-only)

## Crate names

`sovereign-crypto`, `sovereign-network`, `sovereign-protocol`, `sovereign-storage`, `sovereign-api` (not `sovereignchat-crypto`).

## Allowed crate edges

| Crate | May depend on |
|-------|----------------|
| `sovereign-crypto` | (none of the workspace siblings) |
| `sovereign-protocol` | `sovereign-crypto` |
| `sovereign-network` | `sovereign-crypto`, `sovereign-protocol` |
| `sovereign-storage` | `sovereign-crypto` |
| `sovereign-api` | `sovereign-protocol` |
| `server` | all five crates |

Apps call crypto via FFI/WASM only.

## Forbidden

- Circular crate dependencies
- `sovereign-crypto` depending on `server`, UI, Axum, Tonic, Flutter, or Tauri
- Sibling `server` modules importing each other’s structs (traits/events only; wire in `main.rs`)

## ADRs

- Trait-first public APIs
- New architecture → `_config/adr/ADR-XXX-<slug>.md` from `_config/templates/adr-template.md` **before** code
- Do **not** edit historical decisions in `_config/architecture-decisions.md`
- Status: Proposed | Accepted | Rejected | Deprecated

## Enforcement

```bash
python3 scripts/validate_architecture.py
```
