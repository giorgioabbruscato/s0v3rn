# FEAT-076: Desktop Wave A parity (Tauri)

**ID:** FEAT-076  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Companies and power users self-host nodes and need a first-class desktop client. FEAT-057/069 cover Tauri scaffold and WebView build soft gaps; Wave A requires the same product surfaces as mobile FEAT-070–075 against a self-hosted node.

## Behavior

Happy path: user runs Tauri desktop app; unlocks identity (OS key store / sealed path); configures node URL (FEAT-077); uses conversation list/thread/composer, invite, delivery/offline UX, media, mute/block/report, and desktop notifications consistent with mobile Wave A.

Edge cases:

- WebView/build (FEAT-069) **Done** on macOS host; CI remains headless Rust smoke; optional CI WebKit matrix residual on [#12](https://github.com/giorgioabbruscato/s0v3rn/issues/12).
- Feature lag vs mobile → Wave A mobile FEAT-070–075 Done; desktop shell covers list/thread/invite/settings/outbox/mute.
- Emergency web (FEAT-058) remains out of this FEAT.

## Architecture

- UI: `desktop/` Tauri + shared Rust crates (`sovereign-crypto`, protocol clients)
- Prefer shared logic in Rust (`wave_a::Shell`); thin UI layer in `desktop/ui/index.html` (avoid reimplementing crypto in JS)
- Notifications: OS notifications per FEAT-072/ADR-003 content rules (`notification_for` / `local_notify_body`)
- FEAT-069 provides `tauri build` / invoke bridge (`sovereign-desktop-tauri`)

Data flow: same as mobile Wave A against operator node URL.

Dependencies: FEAT-057, FEAT-069, FEAT-070–075, FEAT-077; ADR-001, ADR-003.

## Public APIs / UI Surfaces

- Desktop shells mirroring Wave A screens: list / thread / invite / node settings
- `sovereign_desktop::wave_a::Shell` + `render_html_snapshot`
- Node URL settings
- Errors aligned with mobile typed errors (`DesktopError`)

## Security and Privacy

- No JS/Dart cryptography for identity or message crypto
- Same no-PII logging rules as mobile
- Desktop notifications: no plaintext bodies from network payloads

## Configuration, Limits, and TTLs

- `SOVEREIGN_NODE_URL` / settings UI default to local or operator URL
- Same TTLs as mobile/server FEATs

## Testing

- `cargo test -p sovereign-desktop` (shell + `index.html` hooks)
- `cargo run -p sovereign-desktop --bin sovereign-desktop-smoke`
- `./scripts/desktop_smoke.sh`
- Manual checklist: 070–075 behaviors on Linux/macOS when WebView available (FEAT-069)

## Related Documents

- ADRs: ADR-001, ADR-003
- Phase / sprint: Post-M6 Wave A; `_config/phases/05_PHASE_5_CLIENT_SYSTEMS.md`
- Tasks: TASK-076
- Prerequisites: FEAT-069 (build), FEAT-070–075
- Changelog: Unreleased FEAT-076

## Implementation status

- **Done:** Rust `wave_a::Shell` (list/thread/composer, invite, node URL, outbox, mute/block, ADR-003 notify) + thin `desktop/index.html` panels + smoke/HTML snapshot tests.
- **Residual soft gaps:** (1) Full Tauri WebView IPC / `tauri build` on CI — FEAT-069 / #12. (2) Production Double Ratchet FFI for desktop send — fixture `SMSG` envelope until native bridge.

## How to Operate / Debug

1. `cargo test -p sovereign-desktop` and `./scripts/desktop_smoke.sh`.
2. Open `desktop/index.html` for static Wave A panel preview; set node URL; invite with `Sov_` ID.
3. On WebKit hosts: `cd desktop && npm install && npx tauri --version` — wire invoke → `Shell` per FEAT-069.
4. If `tauri build` fails, see FEAT-069 notes; do not regress Rust smoke.
