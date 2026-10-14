/// ADR-003 wake-only / sealed push payload rules (FEAT-072).
///
/// Network payloads MUST NOT contain plaintext bodies, subjects, or
/// server-asserted display names. Local notifications may use contact labels
/// only after on-device decrypt.
///
/// Example:
/// ```dart
/// assert(PushPayload.validateWakeOnly({'type': 'wake'}));
/// ```
///
/// Security: never log full push tokens or payloads.
class PushPayload {
  PushPayload._();

  static const _forbiddenKeys = {
    'body',
    'message',
    'preview',
    'title',
    'sender',
    'sender_name',
    'subject',
    'plaintext',
  };

  /// Returns true iff [data] is wake-only or sealed-blob-only.
  static bool validateWakeOnly(Map<String, dynamic> data) {
    for (final key in data.keys) {
      final k = key.toLowerCase();
      if (_forbiddenKeys.contains(k)) return false;
    }
    final type = data['type']?.toString();
    if (type != null && type != 'wake' && type != 'sealed') return false;
    return true;
  }

  /// Build a **local** notification after decrypt (never from FCM body).
  static ({String title, String body}) buildLocalNotification({
    String? contactLabel,
    String? plaintextPreview,
  }) {
    // ADR-003: do not put plaintext preview into OS notification for Wave A
    // default — wake + generic / local label only.
    final title = contactLabel ?? 'SovereignChat';
    return (title: title, body: 'New message');
  }
}

/// Honor mute before showing notifications (FEAT-075 / FEAT-072).
class PushNotifyPolicy {
  PushNotifyPolicy({Set<String>? mutedConversationIds})
      : mutedConversationIds = mutedConversationIds ?? {};

  final Set<String> mutedConversationIds;

  bool shouldNotify(String conversationId) =>
      !mutedConversationIds.contains(conversationId);
}
