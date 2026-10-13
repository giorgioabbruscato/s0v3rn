import 'dart:typed_data';

import 'qr_payload.dart';

/// How the verification UI obtains a peer verifying key from a QR scan.
///
/// Production uses a live camera plugin (`mobile_scanner`). Widget tests and CI
/// inject [simulate] so no camera hardware is required. Crypto stays in Rust;
/// this layer only transports public verifying-key bytes.
///
/// Example:
/// ```dart
/// final key = await QrScanSession.simulate(() async => peerKey).scan();
/// ```
///
/// Errors: returns `null` when the user cancels, the payload is unrecognized,
/// or the camera path fails without a valid `sovvk1:` payload.
///
/// Security: never accept or log private keys, mnemonics, or PINs. QR payloads
/// are public verifying-key material only (`QrPayload`).
typedef PeerKeyScanner = Future<Uint8List?> Function();

/// Named constructors for scan strategies used by [VerificationScreen].
class QrScanSession {
  const QrScanSession._(this._scan);

  final PeerKeyScanner _scan;

  /// CI / widget-test path: call [provider] instead of opening a camera.
  factory QrScanSession.simulate(PeerKeyScanner provider) =>
      QrScanSession._(provider);

  /// Decode a raw QR string into a verifying key (shared by camera + tests).
  static Uint8List? keyFromPayload(String payload) =>
      QrPayload.decodeVerifyingKey(payload);

  Future<Uint8List?> scan() => _scan();
}
