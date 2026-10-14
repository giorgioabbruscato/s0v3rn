# Implement notes — FEAT-069

## Done

- Workspace member `desktop/src-tauri` (`sovereign-desktop-tauri`)
- Commands: identity, shell snapshot, contact/thread/send, node URL, health, chat smoke
- `wave_a::Shell` Double Ratchet (`Session::seal` / `encode`) replacing `SMSG` fixture
- `desktop/ui/index.html` + `scripts/tauri_build.sh`
- FEAT/TASK-069 **Done**

## Tests

```bash
cargo test -p sovereign-desktop
cargo test -p sovereign-desktop-tauri --lib
cargo test -p sovereign-crypto --lib wire_encode
npx tauri build --debug   # host WebKit
```
