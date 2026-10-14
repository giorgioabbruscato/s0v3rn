# FEAT-057: Tauri desktop app

**ID:** FEAT-057  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Phase 5 requires a local-first desktop client (Tauri + Rust) with OS keychain persistence and security UX aligned with mobile—deferred from M5.

## Behavior

Happy path: `desktop/` ships with Rust identity/keychain helpers and security UX copy; `./scripts/desktop_smoke.sh` proves identity + 1:1 ciphertext chat against local `sovereign-node`. Full Tauri WebView GUI build is Done via FEAT-069 (`./scripts/tauri_build.sh`); headless smoke remains the CI path.

## Architecture

- UI shell: `desktop/index.html` + `tauri.conf.json` (WebView when available)
- Crypto/store: `sovereign-desktop` → `sovereign-crypto` + `OsKeyringStore`
- CI/host path: `sovereign-desktop-smoke` (no WebKit required)

## Public APIs / UI Surfaces

- `create_and_persist` / `restore` / `os_keychain_store` / `chat_smoke`
- `./scripts/desktop_smoke.sh`

## Security and Privacy

Security UX warnings in UI; sealed blobs only; local node smoke; no PII logs.

## Soft gaps

| Gap | Tracker |
|-----|---------|
| Optional CI WebKit matrix (non-macOS) | [#12](https://github.com/giorgioabbruscato/s0v3rn/issues/12) residual after FEAT-069 |

## Configuration, Limits, and TTLs

`SOVEREIGN_NODE_URL` (smoke default via script: `http://127.0.0.1:18443`)

## Testing

- `cargo test -p sovereign-desktop`
- `./scripts/desktop_smoke.sh`

## Related Documents

- ADRs: ADR-001; `_config/architecture-decisions.md`
- Tasks: TASK-057
- Evidence: `stages/03_verify/output/verify-notes-feat-057.md`

## How to Operate / Debug

1. `./scripts/desktop_smoke.sh`
2. Host with WebView: follow `desktop/README.md` + #12
3. Never point smoke at production cloud
