import 'dart:convert';
import 'dart:typed_data';

import 'conversation_models.dart';
import 'conversation_store.dart';
import 'sealed_blob_backend.dart';

/// Durable conversation store: ciphertext + non-sensitive metadata only (TASK-097).
///
/// Session may hold decrypted [ChatMessage.plaintext] / [ConversationSummary.lastPreview]
/// in RAM. Durable snapshots **never** include plaintext bodies or previews.
///
/// Example:
/// ```dart
/// final store = SealedConversationStore(backend: MemorySealedBlobBackend());
/// await store.appendMessage(msg); // plaintext stripped on flush
/// await store.clearSessionSecrets(); // lock
/// await store.wipe(); // logout
/// ```
///
/// Security: no Dart AEAD — envelope ciphertext from Rust FFI. Soft gap: native
/// SQLCipher `local.db` (FEAT-047) not yet wired; Keystore blob is sealed at rest.
class SealedConversationStore implements ConversationStore {
  SealedConversationStore({
    required SealedBlobBackend backend,
    this.storageKey = defaultStorageKey,
  }) : _backend = backend;

  static const defaultStorageKey = 'sov.chat.v1';

  final SealedBlobBackend _backend;
  final String storageKey;

  final Map<String, ConversationSummary> _conversations = {};
  final Map<String, List<ChatMessage>> _messages = {};
  bool _loaded = false;

  @override
  Future<List<ConversationSummary>> listConversations() async {
    await _ensureLoaded();
    final list = _conversations.values.toList();
    list.sort((a, b) => a.title.compareTo(b.title));
    return list;
  }

  @override
  Future<void> upsertConversation(ConversationSummary summary) async {
    await _ensureLoaded();
    _conversations[summary.id] = summary;
    _messages.putIfAbsent(summary.id, () => []);
    await _flush();
  }

  @override
  Future<ConversationSummary?> getConversation(String id) async {
    await _ensureLoaded();
    return _conversations[id];
  }

  @override
  Future<List<ChatMessage>> messagesFor(String conversationId) async {
    await _ensureLoaded();
    return List.unmodifiable(_messages[conversationId] ?? const []);
  }

  @override
  Future<void> appendMessage(ChatMessage message) async {
    await _ensureLoaded();
    final list = _messages.putIfAbsent(message.conversationId, () => []);
    list.add(message);
    await _flush();
  }

  @override
  Future<void> updateMessage(ChatMessage message) async {
    await _ensureLoaded();
    final list = _messages[message.conversationId];
    if (list == null) return;
    final i = list.indexWhere((m) => m.id == message.id);
    if (i >= 0) list[i] = message;
    await _flush();
  }

  @override
  Future<void> clearUnread(String conversationId) async {
    await _ensureLoaded();
    final c = _conversations[conversationId];
    if (c != null) {
      _conversations[conversationId] = c.copyWith(unreadCount: 0);
      await _flush();
    }
  }

  @override
  Future<void> clearSessionSecrets() async {
    await _ensureLoaded();
    for (final id in _conversations.keys.toList()) {
      final c = _conversations[id]!;
      if (c.lastPreview != null) {
        _conversations[id] = ConversationSummary(
          id: c.id,
          title: c.title,
          kind: c.kind,
          peerOrGroupId: c.peerOrGroupId,
          unreadCount: c.unreadCount,
          lastPreview: null,
        );
      }
    }
    for (final entry in _messages.entries) {
      entry.value.replaceRange(
        0,
        entry.value.length,
        entry.value.map(
          (m) => ChatMessage(
            id: m.id,
            conversationId: m.conversationId,
            ciphertext: m.ciphertext,
            plaintext: null,
            sentAt: m.sentAt,
            direction: m.direction,
            status: m.status,
          ),
        ),
      );
    }
    // Durable already omit secrets; no flush required for strip-only.
  }

  @override
  Future<void> wipe() async {
    _conversations.clear();
    _messages.clear();
    _loaded = true;
    await _backend.delete(storageKey);
  }

  Future<void> _ensureLoaded() async {
    if (_loaded) return;
    _loaded = true;
    final raw = await _backend.read(storageKey);
    if (raw == null || raw.isEmpty) return;
    final map = jsonDecode(utf8.decode(raw)) as Map<String, dynamic>;
    final convs = map['conversations'] as List<dynamic>? ?? const [];
    for (final c in convs) {
      final m = c as Map<String, dynamic>;
      final id = m['id'] as String;
      _conversations[id] = ConversationSummary(
        id: id,
        title: m['title'] as String? ?? id,
        kind: (m['kind'] as String?) == 'group'
            ? ConversationKind.group
            : ConversationKind.direct,
        peerOrGroupId: m['peerOrGroupId'] as String? ?? '',
        unreadCount: m['unreadCount'] as int? ?? 0,
        // Never restore lastPreview from disk.
        lastPreview: null,
      );
      _messages.putIfAbsent(id, () => []);
    }
    final msgs = map['messages'] as List<dynamic>? ?? const [];
    for (final row in msgs) {
      final m = row as Map<String, dynamic>;
      final cid = m['conversationId'] as String;
      final list = _messages.putIfAbsent(cid, () => []);
      list.add(
        ChatMessage(
          id: m['id'] as String,
          conversationId: cid,
          ciphertext: base64Decode(m['ciphertext_b64'] as String),
          plaintext: null,
          sentAt: DateTime.parse(m['sentAt'] as String),
          direction: (m['direction'] as String?) == 'inbound'
              ? MessageDirection.inbound
              : MessageDirection.outbound,
          status: _parseStatus(m['status'] as String?),
        ),
      );
    }
  }

  MessageDeliveryStatus _parseStatus(String? name) {
    return MessageDeliveryStatus.values.firstWhere(
      (e) => e.name == name,
      orElse: () => MessageDeliveryStatus.sent,
    );
  }

  Future<void> _flush() async {
    final payload = <String, dynamic>{
      'v': 1,
      'conversations': _conversations.values.map(_encodeSummary).toList(),
      'messages': _messages.values
          .expand((list) => list)
          .map(_encodeMessage)
          .toList(),
    };
    final bytes = Uint8List.fromList(utf8.encode(jsonEncode(payload)));
    await _backend.write(storageKey, bytes);
  }

  Map<String, dynamic> _encodeSummary(ConversationSummary s) => {
        'id': s.id,
        'title': s.title,
        'kind': s.kind.name,
        'peerOrGroupId': s.peerOrGroupId,
        'unreadCount': s.unreadCount,
        // lastPreview intentionally omitted — never durable.
      };

  Map<String, dynamic> _encodeMessage(ChatMessage m) => {
        'id': m.id,
        'conversationId': m.conversationId,
        'ciphertext_b64': base64Encode(m.ciphertext),
        'sentAt': m.sentAt.toUtc().toIso8601String(),
        'direction': m.direction.name,
        'status': m.status.name,
        // plaintext intentionally omitted — never durable.
      };
}
