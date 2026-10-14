# Implement notes — FEAT-070

- Replaced `ChatSmokeScreen` default in `HomeShell` with `ConversationListScreen`
- Added `mobile/lib/chat/conversation_*.dart`, `composer.dart`, `thread_screen.dart`, `message_crypto_bridge.dart`
- Fixture FFI seal/open for CI; soft gap: native Double Ratchet / group FFI
- Kept `ChatSmokeClient` for node transport adapter (`NodeConversationTransport`)
- Tests: `mobile/test/conversation_ui_test.dart`
