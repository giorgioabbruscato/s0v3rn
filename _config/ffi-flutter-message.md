# Flutter FFI contract — messages & media (Wave A soft-gap close)

Documents the Dart ↔ Rust boundary for Double Ratchet / group seal and file
encryption (FEAT-070 / FEAT-024 / FEAT-030 / FEAT-031 / FEAT-074). Complements
`_config/ffi-flutter-identity.md`.

**Status:** In-repo contract + Rust wire helpers Done. Native mobile cdylib /
device MethodChannel link remains a soft gap until NDK/Xcode ship a linked
plugin (CI keeps `FixtureMessageCryptoBridge` / `FixtureMediaPickerBridge`).

## Rules

1. All AEAD runs in Rust (`sovereign_crypto::Session`, `Group`, `encrypt_file`).
2. Dart holds only opaque ciphertext (`Uint8List`) and conversation ids — never
   message keys, ratchet chains, or file session keys.
3. Errors crossing FFI are codes + safe messages (`SESSION_MISSING`,
   `AEAD_FAILED`, `FILE_TOO_LARGE`) — never plaintext or key material.
4. Wire magic for 1:1 ratchet envelopes: `DR01` (`RATCHET_WIRE_MAGIC`).

## Suggested FFI surface

| FFI function | Rust | Dart sees |
|--------------|------|-----------|
| `session_establish` | `Session::new_initiator` / `new_responder` | ok / `SESSION_MISSING` |
| `message_seal` | `Session::seal` → `RatchetMessage::encode` | `Uint8List` ciphertext |
| `message_open` | `RatchetMessage::decode` → `Session::open` | `Uint8List` plaintext |
| `group_seal` / `group_open` | `Group::seal_message` / `open_message` | opaque bytes |
| `file_encrypt` / `file_decrypt` | `encrypt_file` / `decrypt_file` | opaque file envelope |

Prefer short-lived Rust-owned session handles over exporting chain keys.

## Dart bridges

- `MessageCryptoBridge` — production: MethodChannel `sovereign.message`
- `FixtureMessageCryptoBridge` — CI only (legacy `SMSG` marker; not AEAD)
- `NativeMessageCryptoBridge` — channel invoke; falls back to fixture when
  channel missing (host without cdylib)
- `MediaPickerBridge` / `NativeMediaPickerBridge` — same pattern for FEAT-031

## Soft gaps

| Gap | Tracker / residual |
|-----|-------------------|
| Linked `sovereign-crypto` cdylib in mobile APK/IPA | Device / CI NDK+Xcode job |
| Live X3DH before `session_establish` on clients | Prekey fetch vs home node |
| Gallery pick + OS permissions | Device lab |

## Related

- FEAT-070, FEAT-074, FEAT-076; ADR-001
- `crates/sovereign-crypto/src/ratchet.rs` (`encode` / `decode`)
- `mobile/lib/chat/message_crypto_bridge.dart`
