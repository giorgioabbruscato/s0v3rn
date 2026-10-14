import '../chat/conversation_store.dart';
import '../safety/mute_block_store.dart';

/// Wipe / lock policy for durable chat + safety state (TASK-097).
///
/// - [onLock]: strip in-memory plaintext / previews; keep sealed ciphertext.
/// - [onLogout]: delete durable sealed blobs and memory.
///
/// Example:
/// ```dart
/// await wiper.onLock();
/// await wiper.onLogout();
/// ```
///
/// Security: never logs message bodies. Soft gap: native SQLCipher wipe of
/// `local.db` will call the same hooks when FEAT-047 mobile binding lands.
class SessionDataWiper {
  SessionDataWiper({
    required this.conversations,
    required this.safety,
  });

  final ConversationStore conversations;
  final MuteBlockStore safety;

  /// App lock / background — clear session secrets only.
  Future<void> onLock() async {
    await conversations.clearSessionSecrets();
    await safety.clearSessionSecrets();
  }

  /// Explicit logout — wipe durable sealed state.
  Future<void> onLogout() async {
    await conversations.wipe();
    await safety.wipe();
  }
}
