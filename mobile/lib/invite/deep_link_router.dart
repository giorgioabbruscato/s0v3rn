import 'invite_id.dart';

/// Cold-start deep link handling (FEAT-071 / TASK-098).
///
/// Flow: parse link → require unlock → present add-contact confirm
/// ([PendingInviteHost]). Never silently adds a contact.
///
/// Example:
/// ```dart
/// DeepLinkRouter.capture('https://invite.sovereign.chat/u/Sov_x');
/// // after unlock:
/// final id = DeepLinkRouter.consume();
/// ```
///
/// Errors: invalid links are ignored (no oracle).
///
/// Security: stores peer id only in memory until confirm; never logs full URI
/// with future one-time tokens. Custom `sovereign://` is secondary/spoofable.
class DeepLinkRouter {
  DeepLinkRouter._();

  static String? _pendingPeerId;

  /// Capture an incoming URI before or after unlock.
  static String? capture(String? uri) {
    if (uri == null) return null;
    final id = InviteId.parse(uri);
    if (id != null) _pendingPeerId = id;
    return id;
  }

  /// Pending peer after unlock, or null.
  static String? peek() => _pendingPeerId;

  /// Take and clear pending peer id.
  static String? consume() {
    final id = _pendingPeerId;
    _pendingPeerId = null;
    return id;
  }

  /// Clear without consuming (tests / cancel).
  static void clear() => _pendingPeerId = null;
}
