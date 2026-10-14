# Implement notes — FEAT-076

## Done

- `desktop/src/wave_a.rs` — `Shell` session: list, thread/composer, invite, node URL, outbox, mute/block, ADR-003 notify, HTML snapshot
- `desktop/index.html` — thin Wave A panels (no JS crypto)
- `desktop/src/bin/smoke.rs` — exercises Shell + snapshot
- Tests: shell flows, `index.html` hooks, doctest
- FEAT/TASK-076 **Done**; CHANGELOG; README soft gaps

## Residual soft gaps

1. Full Tauri WebView / `tauri build` + invoke bridge — FEAT-069 / GitHub #12
2. Production Double Ratchet FFI for desktop send — fixture `SMSG` envelope in `Shell::send_text`

## Tests run

```bash
cargo test -p sovereign-desktop
cargo run -p sovereign-desktop --bin sovereign-desktop-smoke
python3 scripts/validate_architecture.py
python3 scripts/check_documentation.py
```
