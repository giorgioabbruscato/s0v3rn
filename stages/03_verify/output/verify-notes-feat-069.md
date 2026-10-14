# Verify notes — FEAT-069 / TASK-069 (Tauri WebView / `tauri build`)

**Date:** 2026-10-14  
**Status:** Done

## Landed

- `desktop/src-tauri` Tauri 2 host (`sovereign-desktop-tauri`) with invoke → `wave_a::Shell`
- `desktop/ui/index.html` isolated `frontendDist` + `withGlobalTauri` bridge
- Double Ratchet seal on desktop send (`DR01` wire); headless smoke updated
- `./scripts/tauri_build.sh` — reproducible host path
- Headless: `cargo test -p sovereign-desktop` + `sovereign-desktop-smoke`

## Evidence (maintainer host)

```text
OS: macOS (darwin) with system WebKit.framework
./scripts/tauri_build.sh / npx tauri build --debug
→ Built application at: target/debug/sovereign-desktop-tauri
cargo test -p sovereign-desktop → OK
cargo test -p sovereign-desktop-tauri --lib → OK
```

## Soft gaps / residuals

| Item | Notes |
|------|-------|
| CI WebKit matrix (Linux) | Optional; headless CI path remains primary — [#12](https://github.com/giorgioabbruscato/s0v3rn/issues/12) |
| X3DH before session root | `ensure_local_session` uses OsRng until live prekey fetch |
| GitHub #12 live comment | `gh` not authenticated on this host — paste verify-notes evidence manually |

## Gates

- architecture + documentation — run at docs pass
- No store upload / cloud deploy
