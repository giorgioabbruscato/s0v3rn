# FEAT-069: Tauri WebView / `tauri build`

**ID:** FEAT-069  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

FEAT-057 shipped `desktop/` with Rust identity/keychain helpers and `sovereign-desktop-smoke` for CI/hosts without WebKit, documenting full `tauri build` / WebView GUI as soft gap [#12](https://github.com/giorgioabbruscato/s0v3rn/issues/12). Closing the gap gives a reproducible desktop GUI build path for Phase 5 clients.

## Behavior

Happy path: on a host with WebKit/platform deps, run `./scripts/tauri_build.sh` or `cd desktop && npx tauri build --debug`; thin UI in `desktop/ui/index.html` invokes Rust `wave_a::Shell` via Tauri IPC; identity create/restore uses memory store in unattended smoke (production `OsKeyringStore` unchanged); 1:1 Double Ratchet seal + optional local-node ciphertext round-trip; headless `cargo test -p sovereign-desktop` + `./scripts/desktop_smoke.sh` remain green without WebKit.

Edge cases:

- CI lacks WebKit → headless Rust smoke is the CI path; maintainer-host `tauri build --debug` is Done evidence (macOS recorded).
- Keychain prompts on host → smoke/Tauri default uses memory store; production path still `os_keychain_store()`.
- Other OS → Done for recorded macOS; residual on #12 for Linux/Windows WebView deps if untested.

## Architecture

- UI: `desktop/ui/index.html` (isolated `frontendDist`)
- Host: `desktop/src-tauri` (`sovereign-desktop-tauri`) → commands → `sovereign-desktop` / `wave_a::Shell`
- Crypto/store: `sovereign-crypto` Double Ratchet + `OsKeyringStore` (ADR-001)
- CI/host fallback: `sovereign-desktop-smoke` (no WebKit)

## Public APIs / UI Surfaces

- Existing: `create_and_persist` / `restore` / `os_keychain_store` / `chat_smoke` / `wave_a::Shell`
- Tauri commands: `identity_create`, `identity_restore`, `shell_snapshot`, `add_contact`, `open_thread`, `send_text`, `set_node_url`, `navigate`, `node_health`, `chat_smoke_roundtrip`
- `./scripts/desktop_smoke.sh` (headless); `./scripts/tauri_build.sh` (WebView)

## Security and Privacy

Security UX warnings in UI; sealed blobs only; local node smoke; no PII logs; never log private keys or mnemonics; do not point smoke at production cloud; no JS cryptography.

## Soft gaps

| Gap | Tracker |
|-----|---------|
| Optional CI matrix job with WebKit (Linux) | [#12](https://github.com/giorgioabbruscato/s0v3rn/issues/12) residual note |
| Production X3DH before session root (desktop uses local OsRng root until prekey fetch) | Documented in `wave_a::Shell::ensure_local_session` |

## Configuration, Limits, and TTLs

`SOVEREIGN_NODE_URL` (smoke default via script: `http://127.0.0.1:18443`). Platform WebView packages per Tauri docs.

## Testing

- Host: `./scripts/tauri_build.sh` → `target/debug/sovereign-desktop-tauri`
- `cargo test -p sovereign-desktop`
- `cargo test -p sovereign-desktop-tauri --lib`
- `./scripts/desktop_smoke.sh`

## Related Documents

- ADRs: ADR-001; `_config/architecture-decisions.md`
- Phase / sprint: `_config/phases/06_IMPLEMENTATION_ROADMAP.md` Task 11.4; `_config/sprints/14_SPRINT_11_TASKS.md`
- Tasks: TASK-069
- Prior: FEAT-057 / FEAT-076; `desktop/README.md`
- Tracker: [#12](https://github.com/giorgioabbruscato/s0v3rn/issues/12)
- Evidence: `stages/03_verify/output/verify-notes-feat-069.md`
- Changelog: Unreleased FEAT-069

## How to Operate / Debug

1. `cd desktop && npm install`
2. `./scripts/tauri_build.sh` or `npx tauri build --debug`
3. Headless CI: `./scripts/desktop_smoke.sh`
4. Never commit secrets or production endpoints into config.
