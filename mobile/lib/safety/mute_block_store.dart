import 'dart:async';
import 'dart:convert';
import 'dart:typed_data';

import '../chat/sealed_blob_backend.dart';

/// Local mute / block preferences (FEAT-075 / TASK-097). Crypto IDs only — no phones.
///
/// Example:
/// ```dart
/// store.mute('c1');
/// store.block('Sov_spam');
/// await store.wipe();
/// ```
///
/// Security: reports must not attach plaintext bodies. Durable sealed path
/// stores peer/conversation crypto ids only (never message plaintext).
class MuteBlockStore {
  MuteBlockStore();

  final Set<String> mutedConversations = {};
  final Set<String> blockedPeerIds = {};
  final List<SpamReport> reports = [];

  void mute(String conversationId) {
    mutedConversations.add(conversationId);
    onChanged();
  }

  void unmute(String conversationId) {
    mutedConversations.remove(conversationId);
    onChanged();
  }

  bool isMuted(String conversationId) =>
      mutedConversations.contains(conversationId);

  void block(String peerId) {
    blockedPeerIds.add(peerId);
    onChanged();
  }

  void unblock(String peerId) {
    blockedPeerIds.remove(peerId);
    onChanged();
  }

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
    onChanged();
  }

  bool canStartChat(String peerId) => !isBlocked(peerId);

  /// Hook for durable subclasses.
  void onChanged() {}

  /// Lock: no plaintext in this store; no-op for memory.
  Future<void> clearSessionSecrets() async {}

  /// Logout / wipe durable + memory.
  Future<void> wipe() async {
    mutedConversations.clear();
    blockedPeerIds.clear();
    reports.clear();
    onChanged();
  }
}

/// Sealed durable mute/block sets (TASK-097) — Keystore blob / future SQLCipher.
class SealedMuteBlockStore extends MuteBlockStore {
  SealedMuteBlockStore({
    required SealedBlobBackend backend,
    this.storageKey = defaultStorageKey,
  }) : _backend = backend;

  static const defaultStorageKey = 'sov.safety.v1';

  final SealedBlobBackend _backend;
  final String storageKey;
  bool _loaded = false;
  bool _loading = false;

  Future<void> ensureLoaded() async {
    if (_loaded || _loading) return;
    _loading = true;
    try {
      final raw = await _backend.read(storageKey);
      if (raw != null && raw.isNotEmpty) {
        final map = jsonDecode(utf8.decode(raw)) as Map<String, dynamic>;
        mutedConversations.addAll(
          (map['muted'] as List<dynamic>? ?? const []).cast<String>(),
        );
        blockedPeerIds.addAll(
          (map['blocked'] as List<dynamic>? ?? const []).cast<String>(),
        );
        for (final r in map['reports'] as List<dynamic>? ?? const []) {
          final m = r as Map<String, dynamic>;
          reports.add(
            SpamReport(
              peerId: m['peerId'] as String,
              conversationId: m['conversationId'] as String?,
              at: DateTime.parse(m['at'] as String),
            ),
          );
        }
      }
      _loaded = true;
    } finally {
      _loading = false;
    }
  }

  @override
  void onChanged() {
    unawaited(_flush());
  }

  @override
  Future<void> wipe() async {
    mutedConversations.clear();
    blockedPeerIds.clear();
    reports.clear();
    _loaded = true;
    await _backend.delete(storageKey);
  }

  Future<void> _flush() async {
    await ensureLoaded();
    final payload = <String, dynamic>{
      'v': 1,
      'muted': mutedConversations.toList()..sort(),
      'blocked': blockedPeerIds.toList()..sort(),
      'reports': reports
          .map(
            (r) => {
              'peerId': r.peerId,
              if (r.conversationId != null) 'conversationId': r.conversationId,
              'at': r.at.toUtc().toIso8601String(),
            },
          )
          .toList(),
    };
    await _backend.write(
      storageKey,
      Uint8List.fromList(utf8.encode(jsonEncode(payload))),
    );
  }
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
