import 'dart:typed_data';

/// Conversation / thread error codes (FEAT-070). Safe user strings only.
enum ConversationErrorCode {
  offline,
  sessionMissing,
  aeadFailed,
  /// Release build missing linked sovereign-crypto plugin (TASK-087).
  nativeMissing,
  sendRejected,
}

/// Typed conversation errors — never include plaintext, keys, or ciphertext hex.
class ConversationException implements Exception {
  ConversationException(this.code, this.message);

  final ConversationErrorCode code;
  final String message;

  @override
  String toString() => 'ConversationException($code)';
}

/// 1:1 vs group thread.
enum ConversationKind { direct, group }

/// Local conversation index row (Wave A).
class ConversationSummary {
  const ConversationSummary({
    required this.id,
    required this.title,
    required this.kind,
    required this.peerOrGroupId,
    this.unreadCount = 0,
    this.lastPreview,
  });

  final String id;
  final String title;
  final ConversationKind kind;

  /// Peer `Sov_` id or group crypto id (local label separate from [title]).
  final String peerOrGroupId;
  final int unreadCount;

  /// Local-only preview after decrypt; never logged.
  final String? lastPreview;

  ConversationSummary copyWith({
    String? title,
    int? unreadCount,
    String? lastPreview,
  }) {
    return ConversationSummary(
      id: id,
      title: title ?? this.title,
      kind: kind,
      peerOrGroupId: peerOrGroupId,
      unreadCount: unreadCount ?? this.unreadCount,
      lastPreview: lastPreview ?? this.lastPreview,
    );
  }
}

/// Outgoing / incoming direction.
enum MessageDirection { outbound, inbound }

/// Delivery UX states (FEAT-073 extends; Wave A uses sent/delivered/failed).
enum MessageDeliveryStatus { pending, sent, delivered, failed }

/// One thread message. Plaintext is device-local only after open.
class ChatMessage {
  const ChatMessage({
    required this.id,
    required this.conversationId,
    required this.ciphertext,
    required this.sentAt,
    required this.direction,
    required this.status,
    this.plaintext,
  });

  final String id;
  final String conversationId;
  final Uint8List ciphertext;
  final String? plaintext;
  final DateTime sentAt;
  final MessageDirection direction;
  final MessageDeliveryStatus status;

  ChatMessage copyWith({
    String? plaintext,
    MessageDeliveryStatus? status,
  }) {
    return ChatMessage(
      id: id,
      conversationId: conversationId,
      ciphertext: ciphertext,
      plaintext: plaintext ?? this.plaintext,
      sentAt: sentAt,
      direction: direction,
      status: status ?? this.status,
    );
  }
}
