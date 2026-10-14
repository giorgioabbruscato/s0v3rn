# Implement notes — Post-M6 Wave A (FEAT-070–077)

## Done

| FEAT | Notes |
|------|--------|
| 070 | Conversation list/thread/composer; HomeShell replaces chat smoke |
| 071 | Invite share + add contact; `sovereign://u/` + `sovid1:` |
| 072 | ADR-003 wake-only allowlist; settings; mute honor; server `POST /api/v1/devices/push` + FCM/APNs stubs |
| 073 | Outbox + delivery ticks |
| 074 | Media limits/bubble; `NativeMediaPickerBridge` + fixture fallback |
| 075 | Mute/block/report store + sheet |
| 076 | Desktop `wave_a::Shell` + FEAT-069 WebView |
| 077 | Node URL settings + health gate |
| ADR-003 | Accepted |
| ADR-004 | Proposed → Accepted (Wave B design-only; no connectors) |

## Soft gaps (true residuals)

| Item | Why blocked | Tracker style |
|------|-------------|---------------|
| Linked mobile `sovereign-crypto` cdylib | Needs NDK/Xcode device/CI link | `_config/ffi-flutter-message.md` |
| Live FCM/APNs device tokens | No device farm / provider credentials | In-repo stubs Done; lab residual |
| Gallery OS permissions | Device lab | Fixture picker CI path |
| Live X3DH before session root | Prekey fetch wiring | Desktop `ensure_local_session` until then |
| Federation live lookup | Optional FEAT-043 path | Hook present |

## Tests

```bash
flutter test test/conversation_ui_test.dart test/invite_ux_test.dart \
  test/push_privacy_test.dart test/delivery_outbox_test.dart \
  test/media_chat_test.dart test/mute_block_report_test.dart \
  test/node_config_test.dart test/home_shell_test.dart
cargo test -p server --lib push::
cargo test -p sovereign-desktop --lib
```
