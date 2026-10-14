# SovereignChat desktop (FEAT-057 / FEAT-076 / FEAT-069)

Tauri + Rust local-first client. **Crypto in Rust only**; OS keychain via `OsKeyringStore` (ADR-001). Wave A UI shell state lives in `sovereign_desktop::wave_a::Shell`; `desktop/ui/index.html` is a thin view (no JS cryptography).

## Smoke (CI / host without WebView)

```bash
# From repo root
cargo test -p sovereign-desktop
cargo test -p sovereign-desktop-tauri --lib
cargo run -p sovereign-desktop --bin sovereign-desktop-smoke
./scripts/desktop_smoke.sh
```

Smoke covers: identity seal/restore, Wave A list/thread/settings shell + Double Ratchet seal, HTML snapshot, optional local-node ciphertext round-trip.

## Tauri WebView / build (FEAT-069)

Recorded host path (macOS with system WebKit):

```bash
cd desktop
npm install
./scripts/tauri_build.sh
# or: npx tauri build --debug
# Binary: target/debug/sovereign-desktop-tauri
# Release artifacts: set TAURI_BUNDLE=1 (bundle.targets still off by default)
```

| Piece | Path |
|-------|------|
| Thin UI | `desktop/ui/index.html` (`frontendDist`) |
| Tauri host | `desktop/src-tauri/` (`sovereign-desktop-tauri`) |
| Config | `desktop/src-tauri/tauri.conf.json` |
| Invoke → Shell | `identity_*`, `add_contact`, `send_text`, … |

Headless CI does **not** require WebKit; use Rust smoke above.

## Wave A surfaces (FEAT-076)

| Surface | Rust | Thin UI |
|---------|------|---------|
| Conversation list / thread / composer | `wave_a::Shell` | `#panel-list`, `#panel-thread` |
| Invite / add contact | `Shell::add_contact` | `#panel-invite` |
| Node URL (FEAT-077) | `parse_node_url` / `set_node_url` | `#panel-settings` |
| Delivery ticks / outbox | `DeliveryStatus`, `flush_outbox` | `.delivery-tick` |
| Mute + wake-only notify (ADR-003) | `mute`, `notification_for` | documented in warn banner |

## Security

- Sealed identity in OS keychain (production path: `os_keychain_store()`)
- Smoke / default Tauri host uses memory store to avoid keychain prompts
- Message seal: Double Ratchet (`DR01` wire); local session root until live X3DH
- Notifications: wake-only / local “New message” — never network plaintext preview (ADR-003)
- Local / operator node only; no store upload / cloud deploy

## Soft gaps

| Gap | Path |
|-----|------|
| Optional CI WebKit matrix (non-macOS) | [#12](https://github.com/giorgioabbruscato/s0v3rn/issues/12) residual |
| Production X3DH session root (vs local `ensure_local_session`) | Prekey fetch vs home node |
| Mobile linked cdylib for message/media FFI | `_config/ffi-flutter-message.md` |
