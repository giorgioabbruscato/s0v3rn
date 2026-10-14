/// Local mute / block preferences (FEAT-075). Crypto IDs only — no phones.
///
/// Example:
/// ```dart
/// store.mute('c1');
/// store.block('Sov_spam');
/// ```
///
/// Security: reports must not attach plaintext bodies.
class MuteBlockStore {
  final Set<String> mutedConversations = {};
  final Set<String> blockedPeerIds = {};
  final List<SpamReport> reports = [];

  void mute(String conversationId) => mutedConversations.add(conversationId);
  void unmute(String conversationId) => mutedConversations.remove(conversationId);
  bool isMuted(String conversationId) =>
      mutedConversations.contains(conversationId);

  void block(String peerId) => blockedPeerIds.add(peerId);
  void unblock(String peerId) => blockedPeerIds.remove(peerId);
  bool isBlocked(String peerId) => blockedPeerIds.contains(peerId);

  /// Submit opaque spam signal (FEAT-010). Never attaches message plaintext.
  void report({required String peerId, String? conversationId}) {
    if (peerId.isEmpty) {
      throw SafetyException('NOT_FOUND', 'Unknown peer');
    }
    reports.add(
      SpamReport(
        peerId: peerId,
        conversationId: conversationId,
        at: DateTime.now().toUtc(),
      ),
    );
  }

  bool canStartChat(String peerId) => !isBlocked(peerId);
}

class SpamReport {
  SpamReport({
    required this.peerId,
    required this.at,
    this.conversationId,
  });

  final String peerId;
  final String? conversationId;
  final DateTime at;
}

class SafetyException implements Exception {
  SafetyException(this.code, this.message);
  final String code;
  final String message;

  @override
  String toString() => 'SafetyException($code)';
}
