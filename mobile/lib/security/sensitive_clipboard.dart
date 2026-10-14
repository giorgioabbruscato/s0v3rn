import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';

/// Allowed clipboard payloads for invite / device UX (TASK-096).
///
/// Recovery phrases, PIN, and sealed blobs must **never** use this helper —
/// there is intentionally no [SensitiveClipboardKind] for them.
enum SensitiveClipboardKind {
  /// Local `Sov_` public identifier.
  publicId,

  /// `sovereign://u/Sov_…` deep link.
  inviteLink,

  /// Short-lived device-link offer string (`sovdev1:…`).
  deviceOffer,
}

/// Host that writes/clears the OS pasteboard with sensitive flags.
abstract class SensitiveClipboardHost {
  Future<void> setSensitive(String text, {required int expireSeconds});

  Future<void> clear();
}

/// MethodChannel `sovereign.clipboard` → Android EXTRA_IS_SENSITIVE / iOS TTL.
class PlatformSensitiveClipboardHost implements SensitiveClipboardHost {
  PlatformSensitiveClipboardHost({MethodChannel? channel})
      : _channel = channel ?? const MethodChannel('sovereign.clipboard');

  final MethodChannel _channel;

  @override
  Future<void> setSensitive(String text, {required int expireSeconds}) async {
    try {
      await _channel.invokeMethod<void>('setSensitive', {
        'text': text,
        'expireSeconds': expireSeconds,
      });
    } on MissingPluginException {
      // Soft fallback for tests / desktop — still schedule Dart clear.
      await Clipboard.setData(ClipboardData(text: text));
    } on PlatformException {
      await Clipboard.setData(ClipboardData(text: text));
    }
  }

  @override
  Future<void> clear() async {
    try {
      await _channel.invokeMethod<void>('clear');
    } on MissingPluginException {
      await Clipboard.setData(const ClipboardData(text: ''));
    } on PlatformException {
      await Clipboard.setData(const ClipboardData(text: ''));
    }
  }
}

/// Copies invite / public-id / device-offer text as sensitive clipboard data.
///
/// Example:
/// ```dart
/// await SensitiveClipboard.instance.copy(
///   kind: SensitiveClipboardKind.publicId,
///   text: 'Sov_…',
/// );
/// ```
///
/// Security: marks Android 13+ clips sensitive; sets iOS pasteboard expiration;
/// auto-clears after [ttl]. Never accepts recovery material (no kind exists).
class SensitiveClipboard {
  SensitiveClipboard({
    SensitiveClipboardHost? host,
    this.ttl = const Duration(seconds: 60),
  }) : _host = host ?? PlatformSensitiveClipboardHost();

  /// Shared production instance (overridable in tests via [debugOverride]).
  static SensitiveClipboard instance = SensitiveClipboard();

  /// Test-only swap; restore with `null`.
  @visibleForTesting
  static set debugOverride(SensitiveClipboard? value) {
    instance = value ?? SensitiveClipboard();
  }

  final SensitiveClipboardHost _host;
  final Duration ttl;
  Timer? _clearTimer;
  String? _lastText;

  /// User-facing snackbar after a sensitive copy.
  static const warningMessage =
      'Copied — expires from clipboard shortly. Do not paste into untrusted apps.';

  Future<void> copy({
    required SensitiveClipboardKind kind,
    required String text,
  }) async {
    // Kind gate documents the allowlist; recovery has no enum value.
    assert(
      kind == SensitiveClipboardKind.publicId ||
          kind == SensitiveClipboardKind.inviteLink ||
          kind == SensitiveClipboardKind.deviceOffer,
    );
    final trimmed = text.trim();
    if (trimmed.isEmpty) return;

    // Platform pasteboard TTL is whole seconds (min 1); Dart clear uses full ttl.
    final seconds = ttl.inSeconds.clamp(1, 300);
    await _host.setSensitive(trimmed, expireSeconds: seconds);
    _lastText = trimmed;
    _clearTimer?.cancel();
    final clearAfter = ttl < const Duration(seconds: 1) ? ttl : Duration(seconds: seconds);
    _clearTimer = Timer(clearAfter, () {
      unawaited(_clearIfOurs(trimmed));
    });
  }

  Future<void> clear() async {
    _clearTimer?.cancel();
    _clearTimer = null;
    _lastText = null;
    await _host.clear();
  }

  Future<void> _clearIfOurs(String expected) async {
    if (_lastText != expected) return;
    await clear();
  }
}
