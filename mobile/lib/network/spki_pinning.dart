import 'dart:convert';
import 'dart:typed_data';

import 'package:crypto/crypto.dart';

/// SPKI SHA-256 pin-set for home-node TLS (TASK-090 / MASVS-NETWORK-1).
///
/// Pins are standard Base64 of SHA-256(SubjectPublicKeyInfo DER), matching
/// Android Network Security Config `pin digest="SHA-256"`.
///
/// Example:
/// ```dart
/// final pins = SpkiPinSet(primary: 'base64…', backup: 'base64…');
/// expect(pins.allowsDer(leafCertDer), isTrue);
/// ```
///
/// Errors: [TlsPinException] (`PIN_MISMATCH`, `PIN_REQUIRED`, `PIN_PARSE`).
///
/// Security: prefer SPKI over whole-cert pins. Rotate via
/// `_config/tls-pin-rotation.md`. Never log DER in telemetry. mTLS client
/// authentication is deferred (residual on TASK-090).
class SpkiPinSet {
  SpkiPinSet({
    required this.primary,
    required this.backup,
    Set<String>? extra,
  }) : extra = extra ?? const {} {
    if (primary.isEmpty || backup.isEmpty) {
      throw ArgumentError('primary and backup SPKI pins are required');
    }
    if (primary == backup) {
      throw ArgumentError('backup pin must differ from primary');
    }
  }

  /// Active leaf (or intermediary) SPKI pin.
  final String primary;

  /// Rotation / standby SPKI pin (must differ from [primary]).
  final String backup;

  /// Optional additional pins (overlap during rotation).
  final Set<String> extra;

  /// All accepted Base64 SHA-256 SPKI digests.
  Set<String> get all => {primary, backup, ...extra};

  /// True when [der] peer certificate SPKI matches this set.
  bool allowsDer(Uint8List der) => all.contains(spkiSha256Base64(der));

  /// True when a precomputed SPKI digest (Base64) is in the set.
  bool allowsDigest(String spkiSha256Base64Digest) =>
      all.contains(spkiSha256Base64Digest);
}

/// Thrown when TLS pinning rejects a peer or pins are missing.
class TlsPinException implements Exception {
  TlsPinException(this.code, this.message);
  final String code;
  final String message;

  @override
  String toString() => 'TlsPinException($code)';
}

/// SHA-256 of SubjectPublicKeyInfo, standard Base64 (no wraps).
String spkiSha256Base64(Uint8List certificateDer) {
  final spki = extractSpki(certificateDer);
  return base64Encode(sha256.convert(spki).bytes);
}

/// Extract SubjectPublicKeyInfo DER from an X.509 certificate DER.
///
/// Format walk only; digest via [package:crypto]. AEAD/keys stay in Rust.
Uint8List extractSpki(Uint8List certificateDer) {
  final root = _readNode(certificateDer, 0);
  if (root.tag != 0x30) {
    throw TlsPinException('PIN_PARSE', 'Expected certificate SEQUENCE');
  }
  final tbs = _readNode(root.content, 0);
  if (tbs.tag != 0x30) {
    throw TlsPinException('PIN_PARSE', 'Expected tbsCertificate SEQUENCE');
  }

  var offset = 0;
  final first = _readNode(tbs.content, offset);
  if (first.tag == 0xa0) {
    offset = first.end;
  }
  // serialNumber, signature, issuer, validity, subject
  for (var i = 0; i < 5; i++) {
    final n = _readNode(tbs.content, offset);
    offset = n.end;
  }
  final spki = _readNode(tbs.content, offset);
  if (spki.tag != 0x30) {
    throw TlsPinException('PIN_PARSE', 'SPKI not found in certificate');
  }
  return Uint8List.sublistView(
    tbs.content,
    spki.start,
    spki.end,
  );
}

class _Node {
  _Node({
    required this.tag,
    required this.start,
    required this.end,
    required this.content,
  });

  final int tag;
  final int start;
  final int end;
  final Uint8List content;
}

_Node _readNode(Uint8List bytes, int offset) {
  if (offset >= bytes.length) {
    throw TlsPinException('PIN_PARSE', 'Unexpected end of DER');
  }
  final start = offset;
  final tag = bytes[offset++];
  if (offset >= bytes.length) {
    throw TlsPinException('PIN_PARSE', 'Truncated length');
  }
  var b = bytes[offset++];
  int len;
  if (b < 0x80) {
    len = b;
  } else {
    final n = b & 0x7f;
    if (n == 0 || n > 4 || offset + n > bytes.length) {
      throw TlsPinException('PIN_PARSE', 'Unsupported DER length');
    }
    len = 0;
    for (var i = 0; i < n; i++) {
      len = (len << 8) | bytes[offset++];
    }
  }
  final contentStart = offset;
  final end = contentStart + len;
  if (end > bytes.length) {
    throw TlsPinException('PIN_PARSE', 'Truncated DER');
  }
  return _Node(
    tag: tag,
    start: start,
    end: end,
    content: Uint8List.sublistView(bytes, contentStart, end),
  );
}
