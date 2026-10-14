import 'dart:convert';
import 'dart:typed_data';

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';

import 'conversation_models.dart';

/// Dart ↔ Rust message seal/open surface (FEAT-070 / FEAT-024 / FEAT-030).
///
/// Production: MethodChannel / flutter_rust_bridge into `sovereign-crypto`
/// Double Ratchet / group `seal_message` / `open_message`. Dart never implements
/// real AEAD — [FixtureMessageCryptoBridge] is CI/debug-only (TASK-087).
///
/// Example:
/// ```dart
/// final sealed = await crypto.seal('c1', utf8.encode('hi'));
/// final plain = await crypto.open('c1', sealed);
/// ```
///
/// Errors: [ConversationErrorCode.sessionMissing], [ConversationErrorCode.aeadFailed],
/// [ConversationErrorCode.nativeMissing] when release builds lack the plugin.
///
/// Security: never log plaintext, keys, or full ciphertext.
abstract class MessageCryptoBridge {
  /// Seal plaintext for [conversationId] → opaque ciphertext bytes.
  Future<Uint8List> seal(String conversationId, Uint8List plaintext);

  /// Open ciphertext for [conversationId] → plaintext bytes.
  Future<Uint8List> open(String conversationId, Uint8List ciphertext);

  /// App entry wiring (TASK-087): native channel; fixture fallback only in debug.
  static MessageCryptoBridge forApp() {
    return NativeMessageCryptoBridge(
      fallback: kDebugMode ? FixtureMessageCryptoBridge() : null,
    );
  }
}

/// MethodChannel production bridge (`sovereign.message`) per
/// `_config/ffi-flutter-message.md`.
///
/// When [fallback] is null (release), missing native plugin fails closed —
/// never silently seals with fixture marker envelopes (TASK-087 / M-01–M-02).
class NativeMessageCryptoBridge implements MessageCryptoBridge {
  NativeMessageCryptoBridge({
    this.channel = const MethodChannel('sovereign.message'),
    this.fallback,
  });

  /// Platform channel name.
  final MethodChannel channel;

  /// Debug/test only. Must be null in release builds.
  final MessageCryptoBridge? fallback;

  @override
  Future<Uint8List> seal(String conversationId, Uint8List plaintext) async {
    try {
      final out = await channel.invokeMethod<List<dynamic>>('seal', {
        'conversation_id': conversationId,
        'plaintext': plaintext,
      });
      if (out == null) {
        throw ConversationException(
          ConversationErrorCode.aeadFailed,
          'Could not encrypt message',
        );
      }
      return Uint8List.fromList(out.cast<int>());
    } on MissingPluginException {
      if (fallback != null) {
        return fallback!.seal(conversationId, plaintext);
      }
      throw ConversationException(
        ConversationErrorCode.nativeMissing,
        'Native crypto unavailable',
      );
    } on PlatformException catch (e) {
      if (e.code == 'NATIVE_MISSING') {
        throw ConversationException(
          ConversationErrorCode.nativeMissing,
          'Native crypto unavailable',
        );
      }
      if (e.code == 'SESSION_MISSING') {
        throw ConversationException(
          ConversationErrorCode.sessionMissing,
          'Session missing — resync required',
        );
      }
      throw ConversationException(
        ConversationErrorCode.aeadFailed,
        'Could not encrypt message',
      );
    }
  }

  @override
  Future<Uint8List> open(String conversationId, Uint8List ciphertext) async {
    try {
      final out = await channel.invokeMethod<List<dynamic>>('open', {
        'conversation_id': conversationId,
        'ciphertext': ciphertext,
      });
      if (out == null) {
        throw ConversationException(
          ConversationErrorCode.aeadFailed,
          'Could not decrypt message',
        );
      }
      return Uint8List.fromList(out.cast<int>());
    } on MissingPluginException {
      if (fallback != null) {
        return fallback!.open(conversationId, ciphertext);
      }
      throw ConversationException(
        ConversationErrorCode.nativeMissing,
        'Native crypto unavailable',
      );
    } on PlatformException catch (e) {
      if (e.code == 'NATIVE_MISSING') {
        throw ConversationException(
          ConversationErrorCode.nativeMissing,
          'Native crypto unavailable',
        );
      }
      if (e.code == 'SESSION_MISSING') {
        throw ConversationException(
          ConversationErrorCode.sessionMissing,
          'Session missing — resync required',
        );
      }
      throw ConversationException(
        ConversationErrorCode.aeadFailed,
        'Could not decrypt message',
      );
    }
  }
}

/// Deterministic fixture seal/open for widget/unit tests (not production AEAD).
///
/// Soft gap: linked native cdylib — see [NativeMessageCryptoBridge].
class FixtureMessageCryptoBridge implements MessageCryptoBridge {
  FixtureMessageCryptoBridge({this.sessionMissing = false});

  /// When true, seal/open throw [ConversationErrorCode.sessionMissing].
  final bool sessionMissing;

  static const _magic = [0x53, 0x4d, 0x53, 0x47]; // 'SMSG'

  @override
  Future<Uint8List> seal(String conversationId, Uint8List plaintext) async {
    if (sessionMissing || conversationId.isEmpty) {
      throw ConversationException(
        ConversationErrorCode.sessionMissing,
        'Session missing — resync required',
      );
    }
    if (plaintext.isEmpty) {
      throw ConversationException(
        ConversationErrorCode.aeadFailed,
        'Could not encrypt message',
      );
    }
    final idBytes = utf8.encode(conversationId);
    final out = Uint8List(4 + 1 + idBytes.length + plaintext.length);
    out.setAll(0, _magic);
    out[4] = idBytes.length & 0xff;
    out.setAll(5, idBytes);
    out.setAll(5 + idBytes.length, plaintext);
    return out;
  }

  @override
  Future<Uint8List> open(String conversationId, Uint8List ciphertext) async {
    if (sessionMissing) {
      throw ConversationException(
        ConversationErrorCode.sessionMissing,
        'Session missing — resync required',
      );
    }
    if (ciphertext.length < 6 ||
        ciphertext[0] != _magic[0] ||
        ciphertext[1] != _magic[1] ||
        ciphertext[2] != _magic[2] ||
        ciphertext[3] != _magic[3]) {
      throw ConversationException(
        ConversationErrorCode.aeadFailed,
        'Could not decrypt message',
      );
    }
    final idLen = ciphertext[4];
    if (ciphertext.length < 5 + idLen) {
      throw ConversationException(
        ConversationErrorCode.aeadFailed,
        'Could not decrypt message',
      );
    }
    final id = utf8.decode(ciphertext.sublist(5, 5 + idLen));
    if (id != conversationId) {
      throw ConversationException(
        ConversationErrorCode.aeadFailed,
        'Could not decrypt message',
      );
    }
    return Uint8List.fromList(ciphertext.sublist(5 + idLen));
  }
}
