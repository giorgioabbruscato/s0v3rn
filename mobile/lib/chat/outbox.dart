import 'conversation_models.dart';

/// Offline send queue (FEAT-073). Plaintext kept only in sealed/local memory.
///
/// Example:
/// ```dart
/// outbox.enqueue(pending);
/// final next = outbox.pending;
/// ```
///
/// Errors: QUEUE_FULL when capacity exceeded.
///
/// Security: do not log outbox plaintext bodies.
class OutboxQueue {
  OutboxQueue({this.maxSize = 100});

  final int maxSize;
  final List<ChatMessage> _items = [];

  List<ChatMessage> get pending =>
      List.unmodifiable(_items.where((m) => m.status == MessageDeliveryStatus.pending || m.status == MessageDeliveryStatus.failed));

  void enqueue(ChatMessage message) {
    if (_items.length >= maxSize) {
      throw ConversationException(
        ConversationErrorCode.sendRejected,
        'Outbox full — delete failed items and retry',
      );
    }
    _items.add(message.copyWith(status: MessageDeliveryStatus.pending));
  }

  void markSent(String messageId) {
    _replace(messageId, (m) => m.copyWith(status: MessageDeliveryStatus.sent));
  }

  void markDelivered(String messageId) {
    _replace(
      messageId,
      (m) => m.copyWith(status: MessageDeliveryStatus.delivered),
    );
  }

  void markFailed(String messageId) {
    _replace(messageId, (m) => m.copyWith(status: MessageDeliveryStatus.failed));
  }

  void remove(String messageId) {
    _items.removeWhere((m) => m.id == messageId);
  }

  void _replace(String id, ChatMessage Function(ChatMessage) fn) {
    final i = _items.indexWhere((m) => m.id == id);
    if (i >= 0) _items[i] = fn(_items[i]);
  }
}

/// Map delivery status to UI tick labels (no read receipts).
String deliveryLabel(MessageDeliveryStatus status) {
  switch (status) {
    case MessageDeliveryStatus.pending:
      return 'Pending';
    case MessageDeliveryStatus.sent:
      return 'Sent';
    case MessageDeliveryStatus.delivered:
      return 'Delivered';
    case MessageDeliveryStatus.failed:
      return 'Failed';
  }
}
