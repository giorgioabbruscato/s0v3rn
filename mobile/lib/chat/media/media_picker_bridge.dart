import 'dart:typed_data';

import 'package:flutter/services.dart';

import 'media_models.dart';

/// Pick + encrypt media via Rust FFI (FEAT-074 / FEAT-031).
///
/// Soft gap: gallery permissions + linked cdylib on device lab.
abstract class MediaPickerBridge {
  Future<({MediaAttachment meta, Uint8List ciphertext})> pickAndEncrypt({
    required int byteLength,
    String mimeType = 'image/jpeg',
  });
}

/// MethodChannel `sovereign.media` → Rust `encrypt_file` (see ffi-flutter-message.md).
///
/// Falls back to [fallback] when the plugin is missing.
class NativeMediaPickerBridge implements MediaPickerBridge {
  NativeMediaPickerBridge({
    this.channel = const MethodChannel('sovereign.media'),
    MediaPickerBridge? fallback,
  }) : fallback = fallback ?? FixtureMediaPickerBridge();

  final MethodChannel channel;
  final MediaPickerBridge fallback;

  @override
  Future<({MediaAttachment meta, Uint8List ciphertext})> pickAndEncrypt({
    required int byteLength,
    String mimeType = 'image/jpeg',
  }) async {
    final reason = MediaLimits.rejectReason(byteLength);
    if (reason != null) {
      throw MediaException('FILE_TOO_LARGE', reason);
    }
    try {
      final out = await channel.invokeMethod<Map<Object?, Object?>>('pick_and_encrypt', {
        'byte_length': byteLength,
        'mime_type': mimeType,
      });
      if (out == null) {
        throw MediaException('AEAD_FAILED', 'Could not encrypt media');
      }
      final ct = out['ciphertext'];
      final cid = out['content_id']?.toString() ?? 'cid-native';
      if (ct is! List) {
        throw MediaException('AEAD_FAILED', 'Could not encrypt media');
      }
      final meta = MediaAttachment(
        contentId: cid,
        tier: MediaLimits.tierFor(byteLength),
        byteLength: byteLength,
        mimeType: mimeType,
      );
      return (
        meta: meta,
        ciphertext: Uint8List.fromList(ct.cast<int>()),
      );
    } on MissingPluginException {
      return fallback.pickAndEncrypt(byteLength: byteLength, mimeType: mimeType);
    } on PlatformException catch (e) {
      throw MediaException(e.code, e.message ?? 'Could not encrypt media');
    }
  }
}

class FixtureMediaPickerBridge implements MediaPickerBridge {
  @override
  Future<({MediaAttachment meta, Uint8List ciphertext})> pickAndEncrypt({
    required int byteLength,
    String mimeType = 'image/jpeg',
  }) async {
    final reason = MediaLimits.rejectReason(byteLength);
    if (reason != null) {
      throw MediaException('FILE_TOO_LARGE', reason);
    }
    final tier = MediaLimits.tierFor(byteLength);
    final meta = MediaAttachment(
      contentId: 'cid-${DateTime.now().millisecondsSinceEpoch}',
      tier: tier,
      byteLength: byteLength,
      mimeType: mimeType,
    );
    // Opaque fixture ciphertext — not Dart AEAD.
    final ciphertext = Uint8List.fromList([
      0x46, 0x49, 0x4c, 0x45, // 'FILE'
      ...List<int>.generate(16, (i) => (i + byteLength) & 0xff),
    ]);
    return (meta: meta, ciphertext: ciphertext);
  }
}

class MediaException implements Exception {
  MediaException(this.code, this.message);
  final String code;
  final String message;

  @override
  String toString() => 'MediaException($code)';
}
