import 'dart:convert';
import 'dart:typed_data';

/// Encode/decode public verifying-key bytes for QR exchange (no private material).
class QrPayload {
  static const prefix = 'sovvk1:';

  /// Encode 32-byte verifying key as a QR string.
  static String encodeVerifyingKey(Uint8List verifyingKey) {
    if (verifyingKey.length != 32) {
      throw ArgumentError('verifying key must be 32 bytes');
    }
    return '$prefix${base64Url.encode(verifyingKey)}';
  }

  /// Decode QR string back to verifying key bytes.
  static Uint8List? decodeVerifyingKey(String payload) {
    if (!payload.startsWith(prefix)) return null;
    try {
      final raw = base64Url.decode(payload.substring(prefix.length));
      if (raw.length != 32) return null;
      return Uint8List.fromList(raw);
    } catch (_) {
      return null;
    }
  }
}
