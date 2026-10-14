import 'dart:convert';
import 'dart:typed_data';

import 'chat_smoke_client.dart';
import 'conversation_models.dart';
import 'conversation_store.dart';
import 'message_crypto_bridge.dart';
import 'outbox.dart';

/// Transport for sealed ciphertext to/from a dumb node (FEAT-038 / FEAT-051).
abstract class ConversationTransport {
  Future<bool> isOnline();

  Future<void> sendCiphertext({
    required String messageId,
    required String swarmId,
    required Uint8List ciphertext,
  });
}

/// Fixture transport for widget tests (no live node).
class FixtureConversationTransport implements ConversationTransport {
  FixtureConversationTransport({this.online = true, this.rejectSend = false});

  bool online;
  final bool rejectSend;
  final List<Uint8List> sent = [];

  @override
  Future<bool> isOnline() async => online;

  @override
  Future<void> sendCiphertext({
    required String messageId,
    required String swarmId,
    required Uint8List ciphertext,
  }) async {
    if (!online) {
      throw ConversationException(
        ConversationErrorCode.offline,
        'Node unreachable — try again when online',
      );
    }
    if (rejectSend) {
      throw ConversationException(
        ConversationErrorCode.sendRejected,
        'Send rejected',
      );
    }
    sent.add(Uint8List.fromList(ciphertext));
  }
}

/// Adapts [ChatSmokeClient] to [ConversationTransport].
class NodeConversationTransport implements ConversationTransport {
  NodeConversationTransport(this.client);

  final ChatSmokeClient client;

  @override
  Future<bool> isOnline() => client.health();

  @override
  Future<void> sendCiphertext({
    required String messageId,
    required String swarmId,
    required Uint8List ciphertext,
  }) async {
    try {
      await client.sendCiphertext(
        messageId: messageId,
        swarmId: swarmId,
        ciphertext: ciphertext,
      );
    } on ChatSmokeException {
      throw ConversationException(
        ConversationErrorCode.sendRejected,
        'Send rejected',
      );
    } on Object {
      throw ConversationException(
        ConversationErrorCode.offline,
        'Node unreachable — try again when online',
      );
    }
  }
}

/// Orchestrates local index, Rust seal/open bridge, and node send (FEAT-070).
///
/// Example:
/// ```dart
/// final msg = await service.sendText(conversationId: 'c1', plaintext: 'hi');
/// final thread = await service.loadThread('c1');
/// ```
///
/// Errors: offline, session missing, AEAD failed, send rejected — safe strings.
///
/// Security: plaintext only in memory / sealed local store; never logged.
class ConversationService {
  ConversationService({
    required this.store,
    required this.crypto,
    required this.transport,
    OutboxQueue? outbox,
  }) : outbox = outbox ?? OutboxQueue();

  final ConversationStore store;
  final MessageCryptoBridge crypto;
  final ConversationTransport transport;
  final OutboxQueue outbox;

  Future<List<ConversationSummary>> listConversations() =>
      store.listConversations();

  Future<void> ensureConversation(ConversationSummary summary) =>
      store.upsertConversation(summary);

  /// Decrypt all stored envelopes for a thread (fails closed on AEAD error).
  Future<List<ChatMessage>> loadThread(String conversationId) async {
    final raw = await store.messagesFor(conversationId);
    final out = <ChatMessage>[];
    for (final m in raw) {
      if (m.plaintext != null) {
        out.add(m);
        continue;
      }
      try {
        final plain = await crypto.open(conversationId, m.ciphertext);
        final opened = m.copyWith(plaintext: utf8.decode(plain));
        await store.updateMessage(opened);
        out.add(opened);
      } on ConversationException {
        rethrow;
      } on Object {
        throw ConversationException(
          ConversationErrorCode.aeadFailed,
          'Could not decrypt message',
        );
      }
    }
    await store.clearUnread(conversationId);
    return out;
  }

  /// Seal via FFI bridge, send ciphertext to node, keep plaintext in session
  /// memory only (durable stores strip plaintext — TASK-097).
  ///
  /// When [queueIfOffline] is true (FEAT-073), enqueue pending instead of
  /// throwing [ConversationErrorCode.offline].
  Future<ChatMessage> sendText({
    required String conversationId,
    required String plaintext,
    bool queueIfOffline = false,
  }) async {
    final conv = await store.getConversation(conversationId);
    if (conv == null) {
      throw ConversationException(
        ConversationErrorCode.sessionMissing,
        'Conversation not found',
      );
    }

    final plainBytes = Uint8List.fromList(utf8.encode(plaintext));
    final ciphertext = await crypto.seal(conversationId, plainBytes);
    final id = 'm-${DateTime.now().toUtc().millisecondsSinceEpoch}';
    final online = await transport.isOnline();

    if (!online) {
      if (!queueIfOffline) {
        throw ConversationException(
          ConversationErrorCode.offline,
          'Node unreachable — try again when online',
        );
      }
      final pending = ChatMessage(
        id: id,
        conversationId: conversationId,
        ciphertext: ciphertext,
        plaintext: plaintext,
        sentAt: DateTime.now().toUtc(),
        direction: MessageDirection.outbound,
        status: MessageDeliveryStatus.pending,
      );
      outbox.enqueue(pending);
      await store.appendMessage(pending);
      await store.upsertConversation(
        conv.copyWith(lastPreview: plaintext, unreadCount: 0),
      );
      return pending;
    }

    await transport.sendCiphertext(
      messageId: id,
      swarmId: conversationId,
      ciphertext: ciphertext,
    );

    final msg = ChatMessage(
      id: id,
      conversationId: conversationId,
      ciphertext: ciphertext,
      plaintext: plaintext,
      sentAt: DateTime.now().toUtc(),
      direction: MessageDirection.outbound,
      status: MessageDeliveryStatus.sent,
    );
    await store.appendMessage(msg);
    await store.upsertConversation(
      conv.copyWith(lastPreview: plaintext, unreadCount: 0),
    );
    return msg;
  }

  /// Flush pending outbox when connectivity returns (FEAT-073).
  Future<int> flushOutbox() async {
    if (!await transport.isOnline()) return 0;
    var n = 0;
    for (final m in List<ChatMessage>.from(outbox.pending)) {
      try {
        await transport.sendCiphertext(
          messageId: m.id,
          swarmId: m.conversationId,
          ciphertext: m.ciphertext,
        );
        outbox.markSent(m.id);
        outbox.remove(m.id);
        final updated = m.copyWith(status: MessageDeliveryStatus.sent);
        await store.updateMessage(updated);
        n++;
      } on ConversationException {
        outbox.markFailed(m.id);
        await store.updateMessage(
          m.copyWith(status: MessageDeliveryStatus.failed),
        );
      }
    }
    return n;
  }

  /// Mark local ACK/delivered tick (not a read receipt).
  Future<void> markDelivered(String conversationId, String messageId) async {
    final msgs = await store.messagesFor(conversationId);
    for (final m in msgs) {
      if (m.id == messageId) {
        await store.updateMessage(
          m.copyWith(status: MessageDeliveryStatus.delivered),
        );
        outbox.markDelivered(messageId);
        return;
      }
    }
  }
}
