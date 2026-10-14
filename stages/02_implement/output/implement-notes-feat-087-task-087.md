# Implement notes — TASK-087 (FFI fail-closed)

## Landed

- `NativeIdentityFfi` (`sovereign.identity`) + fail-closed when `fallback == null`
- `NativeMessageCryptoBridge` no longer defaults to fixture; release uses `fallback: null`
- `IdentityFfiBridge.forApp()` / `MessageCryptoBridge.forApp()` — debug may inject fixture
- Entrypoints: `main.dart`, `home_shell.dart`, `gated_home.dart`
- Tests: `mobile/test/ffi_fail_closed_test.dart`

## Remaining for Done

- Package/link `sovereign-crypto` for Android NDK + iOS so MethodChannels perform real AEAD
- Device-lab wrong-PIN / round-trip evidence

## Verify

```bash
/Users/giorgio/flutter/bin/flutter test test/ffi_fail_closed_test.dart
```
