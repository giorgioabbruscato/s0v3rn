# FEAT-069: Tauri WebView / `tauri build`

**ID:** FEAT-069  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

FEAT-057 shipped `desktop/` with Rust identity/keychain helpers and `sovereign-desktop-smoke` for CI/hosts without WebKit, documenting full `tauri build` / WebView GUI as soft gap [#12](https://github.com/giorgioabbruscato/s0v3rn/issues/12). Closing the gap gives a reproducible desktop GUI build path for Phase 5 clients.

## Behavior

Happy path: on a host (or CI job) with WebKit/platform deps, run documented `tauri build` (or `tauri dev` smoke) from `desktop/`; identity persist/restore via OS keychain path; 1:1 ciphertext chat smoke against local `sovereign-node` through WebView or documented equivalent; update `desktop/README.md` with recorded commands and artifact locations; Rust smoke without WebKit remains green; close or update #12.

Edge cases:

- CI lacks WebKit → document maintainer-host path as Done evidence; optional future CI matrix job.
- Keychain prompts on host → document unlock/smoke store fallback for unattended runs without weakening production default.
- Build fails on one OS → Done for recorded OS; residual noted on #12 for others.

## Architecture

- UI shell: `desktop/index.html` + `tauri.conf.json` + `src-tauri` (wire main when WebView available)
- Crypto/store: `sovereign-desktop` → `sovereign-crypto` + `OsKeyringStore` (ADR-001)
- CI/host fallback: `sovereign-desktop-smoke` (no WebKit)

## Public APIs / UI Surfaces

- Existing: `create_and_persist` / `restore` / `os_keychain_store` / `chat_smoke`
- New/updated: Tauri commands exposed to WebView as needed for identity + chat smoke
- `./scripts/desktop_smoke.sh` (Rust path retained)

## Security and Privacy

Security UX warnings in UI; sealed blobs only; local node smoke; no PII logs; never log private keys or mnemonics; do not point smoke at production cloud.

## Configuration, Limits, and TTLs

`SOVEREIGN_NODE_URL` (smoke default via script: `http://127.0.0.1:18443`). Platform WebView packages per Tauri docs.

## Testing

- Host: `npx tauri build` (or documented equivalent) + GUI/chat smoke
- `cargo test -p sovereign-desktop`
- `./scripts/desktop_smoke.sh`

## Related Documents

- ADRs: ADR-001; `_config/architecture-decisions.md`
- Phase / sprint: `_config/phases/06_IMPLEMENTATION_ROADMAP.md` Task 11.4; `_config/sprints/14_SPRINT_11_TASKS.md`
- Tasks: TASK-069
- Prior: FEAT-057; `desktop/README.md`
- Tracker: [#12](https://github.com/giorgioabbruscato/s0v3rn/issues/12)
- Changelog: Unreleased item referencing FEAT-069 (after implement)

## How to Operate / Debug

1. Install platform WebView deps; `cd desktop && npm install`.
2. Follow updated `desktop/README.md` for `tauri build` / smoke.
3. Keep Rust smoke for headless CI.
4. Never commit secrets or production endpoints into config.
