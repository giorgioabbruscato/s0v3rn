import 'conversation_models.dart';

/// Local conversation index + message history (FEAT-070 / TASK-097).
///
/// Durable implementations must persist ciphertext + non-sensitive metadata
/// only (never plaintext bodies or previews). Server stores ciphertext only.
/// Security: do not log plaintext previews or message bodies.
abstract class ConversationStore {
  Future<List<ConversationSummary>> listConversations();

  Future<void> upsertConversation(ConversationSummary summary);

  Future<ConversationSummary?> getConversation(String id);

  Future<List<ChatMessage>> messagesFor(String conversationId);

  Future<void> appendMessage(ChatMessage message);

  Future<void> updateMessage(ChatMessage message);

  Future<void> clearUnread(String conversationId);

  /// Lock: strip in-memory plaintext / previews; keep durable ciphertext.
  Future<void> clearSessionSecrets();

  /// Logout: delete durable sealed state and memory.
  Future<void> wipe();
}

/// In-memory store for CI / unit tests (not production persistence).
class MemoryConversationStore implements ConversationStore {
  final Map<String, ConversationSummary> _conversations = {};
  final Map<String, List<ChatMessage>> _messages = {};

  @override
  Future<List<ConversationSummary>> listConversations() async {
    final list = _conversations.values.toList();
    list.sort((a, b) => a.title.compareTo(b.title));
    return list;
  }

  @override
  Future<void> upsertConversation(ConversationSummary summary) async {
    _conversations[summary.id] = summary;
    _messages.putIfAbsent(summary.id, () => []);
  }

  @override
  Future<ConversationSummary?> getConversation(String id) async =>
      _conversations[id];

  @override
  Future<List<ChatMessage>> messagesFor(String conversationId) async {
    return List.unmodifiable(_messages[conversationId] ?? const []);
  }

  @override
  Future<void> appendMessage(ChatMessage message) async {
    final list = _messages.putIfAbsent(message.conversationId, () => []);
    list.add(message);
  }

  @override
  Future<void> updateMessage(ChatMessage message) async {
    final list = _messages[message.conversationId];
    if (list == null) return;
    final i = list.indexWhere((m) => m.id == message.id);
    if (i >= 0) list[i] = message;
  }

  @override
  Future<void> clearUnread(String conversationId) async {
    final c = _conversations[conversationId];
    if (c != null) {
      _conversations[conversationId] = c.copyWith(unreadCount: 0);
    }
  }

  @override
  Future<void> clearSessionSecrets() async {
    for (final id in _conversations.keys.toList()) {
      final c = _conversations[id]!;
      if (c.lastPreview != null) {
        _conversations[id] = ConversationSummary(
          id: c.id,
          title: c.title,
          kind: c.kind,
          peerOrGroupId: c.peerOrGroupId,
          unreadCount: c.unreadCount,
        );
      }
    }
    for (final entry in _messages.entries) {
      for (var i = 0; i < entry.value.length; i++) {
        final m = entry.value[i];
        if (m.plaintext != null) {
          entry.value[i] = ChatMessage(
            id: m.id,
            conversationId: m.conversationId,
            ciphertext: m.ciphertext,
            sentAt: m.sentAt,
            direction: m.direction,
            status: m.status,
          );
        }
      }
    }
  }

  @override
  Future<void> wipe() async {
    _conversations.clear();
    _messages.clear();
  }
}
