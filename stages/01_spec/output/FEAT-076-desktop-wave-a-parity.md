# FEAT-076: Desktop Wave A parity (Tauri)

**ID:** FEAT-076  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Companies and power users self-host nodes and need a first-class desktop client. FEAT-057/069 cover Tauri scaffold and WebView build soft gaps; Wave A requires the same product surfaces as mobile FEAT-070–075 against a self-hosted node.

## Behavior

Happy path: user runs Tauri desktop app; unlocks identity (OS key store / sealed path); configures node URL (FEAT-077); uses conversation list/thread/composer, invite, delivery/offline UX, media, mute/block/report, and desktop notifications consistent with mobile Wave A.

Edge cases:

- WebView/build soft gap (FEAT-069) → desktop parity Done only when app builds and smoke passes on supported host OS; document residual.
- Feature lag vs mobile → track checklist; do not claim parity until 070–075 behaviors work.
- Emergency web (FEAT-058) remains out of this FEAT.

## Architecture

- UI: `desktop/` Tauri + shared Rust crates (`sovereign-crypto`, protocol clients)
- Prefer shared logic in Rust; thin UI layer (avoid reimplementing crypto in JS)
- Notifications: OS notifications per FEAT-072/ADR-003 content rules
- Depends on FEAT-069 for reliable `tauri build` where still open

Data flow: same as mobile Wave A against operator node URL.

Dependencies: FEAT-057, FEAT-069, FEAT-070–075, FEAT-077; ADR-001, ADR-003.

## Public APIs / UI Surfaces

- Desktop shells mirroring Wave A screens
- Node URL settings
- Errors aligned with mobile typed errors

## Security and Privacy

- No JS/Dart cryptography for identity or message crypto
- Same no-PII logging rules as mobile
- Desktop notifications: no plaintext bodies from network payloads

## Configuration, Limits, and TTLs

- `SOVEREIGN_NODE_URL` / settings UI default to local or operator URL
- Same TTLs as mobile/server FEATs

## Testing

- Desktop smoke script (extend existing Tauri smoke)
- Manual checklist: 070–075 behaviors on Linux/macOS (Windows if supported)
- CI: build + headless smoke where feasible

## Related Documents

- ADRs: ADR-001, ADR-003
- Phase / sprint: Post-M6 Wave A; `_config/phases/05_PHASE_5_CLIENT_SYSTEMS.md`
- Tasks: TASK-076
- Prerequisites: FEAT-069 (build), FEAT-070–075
- Changelog: Unreleased FEAT-076

## How to Operate / Debug

1. `tauri build` / dev; set node URL; unlock; send 1:1 and group message.
2. Verify notifications wake-only; media and mute work.
3. If build fails, see FEAT-069 notes before claiming FEAT-076 Done.
