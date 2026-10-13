# SovereignChat desktop (FEAT-057)

Tauri + Rust local-first client scaffold. **Crypto in Rust only**; OS keychain via `OsKeyringStore` (ADR-001).

## Smoke (CI / host without WebView)

```bash
# From repo root
cargo test -p sovereign-desktop
cargo run -p sovereign-desktop --bin sovereign-desktop-smoke
# Optional chat against local node:
# SOVEREIGN_NODE_URL=http://127.0.0.1:18443 ./scripts/mobile_chat_smoke.sh  # or start sovereign-node
```

## Tauri webview (host with WebKit / platform deps)

```bash
cd desktop
npm install
npx tauri --version
# Full GUI: wire src-tauri main when WebView available — soft gap on headless CI.
# Config: tauri.conf.json · UI: index.html · icons: src-tauri/icons/
```

## Security

- Sealed identity in OS keychain (production path: `os_keychain_store()`)
- Smoke uses memory store in CI to avoid keychain prompts
- Local node only; no store upload / cloud deploy

## Soft gaps

| Gap | Path |
|-----|------|
| Full `tauri build` needs platform WebView | Documented host path; Rust smoke always green |
| Rich chat UX | Ciphertext REST smoke only (same as FEAT-051) |
