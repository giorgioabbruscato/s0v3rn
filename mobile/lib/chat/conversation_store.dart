import 'conversation_models.dart';

/// Local conversation index + message history (FEAT-070).
///
/// Wave A: in-memory / device-sealed path. Server stores ciphertext only.
/// Security: do not log plaintext previews or message bodies.
abstract class ConversationStore {
  Future<List<ConversationSummary>> listConversations();

  Future<void> upsertConversation(ConversationSummary summary);

  Future<ConversationSummary?> getConversation(String id);

  Future<List<ChatMessage>> messagesFor(String conversationId);

  Future<void> appendMessage(ChatMessage message);

  Future<void> updateMessage(ChatMessage message);

  Future<void> clearUnread(String conversationId);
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
}
