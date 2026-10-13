# FEAT-057: Tauri desktop app

**ID:** FEAT-057  
**Status:** In progress  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Phase 5 requires a local-first desktop client (Tauri + Rust) with OS keychain persistence and security UX aligned with mobile—deferred from M5.

## Behavior

Happy path: `desktop/` Tauri app builds; sealed identity persists via OS keychain (`OsKeyringStore` / ADR-001); smoke identity + 1:1 ciphertext chat against local `sovereign-node`.

## Architecture

- UI: Tauri webview (minimal HTML/JS; no Dart crypto)
- Crypto: `sovereign-crypto` in Rust commands only
- Store: `sovereign-storage::OsKeyringStore`
- Network smoke: HTTP to local node (same as FEAT-051 chat smoke)

## Public APIs / UI Surfaces

- Tauri commands: identity seal/store/load, chat health/send/fetch
- `desktop/README.md` operate notes

## Security and Privacy

No PII in logs; sealed blobs only in keychain; local node only for smoke.

## Configuration, Limits, and TTLs

`SOVEREIGN_NODE_URL` default `http://127.0.0.1:8443`

## Testing

- `cargo test -p sovereign-desktop` (lib helpers)
- Optional `cargo tauri build` when toolchain present (soft gap otherwise)

## Related Documents

- ADRs: ADR-001; `_config/architecture-decisions.md`
- Tasks: TASK-057
- Phase: `_config/phases/05_PHASE_5_CLIENT_SYSTEMS.md`
- Roadmap Task 9.1

## How to Operate / Debug

1. `cd desktop && npm install && npm run tauri dev` (when icons/toolchain ready)
2. Or exercise Rust lib tests for keychain/smoke helpers
3. Never point smoke at production cloud
