import 'dart:io';
import 'dart:typed_data';

import 'package:flutter/foundation.dart';
import 'package:http/http.dart' as http;
import 'package:http/io_client.dart';

import 'spki_pinning.dart';

/// Builds an [http.Client] that enforces [SpkiPinSet] on HTTPS (TASK-090).
///
/// Uses [SecurityContext] with trusted roots disabled so every certificate
/// is presented to [HttpClient.badCertificateCallback], where SPKI pins are
/// checked. A user-installed MITM CA therefore cannot bypass pins.
///
/// Example:
/// ```dart
/// final client = createPinnedHttpClient(pins);
/// ```
///
/// Errors: handshake fails with [TlsPinException] / socket errors on mismatch.
///
/// Security: cleartext `http://` is unchanged (loopback/lab). Production HTTPS
/// must supply a pin-set — see [requirePinsForHttps].
http.Client createPinnedHttpClient(SpkiPinSet pins) {
  final ctx = SecurityContext(withTrustedRoots: false);
  final io = HttpClient(context: ctx);
  io.badCertificateCallback = (X509Certificate cert, String host, int port) {
    try {
      return pins.allowsDer(Uint8List.fromList(cert.der));
    } on TlsPinException {
      return false;
    }
  };
  return IOClient(io);
}

/// Default HTTP client for a node [baseUrl].
///
/// - `http://` → stock client (lab / loopback)
/// - `https://` + [pins] → pinned client
/// - `https://` without pins in release → throws [TlsPinException] `PIN_REQUIRED`
/// - `https://` without pins in debug → stock client (lab self-signed soft path)
http.Client httpClientForNodeUrl(
  String baseUrl, {
  SpkiPinSet? pins,
  http.Client? override,
}) {
  if (override != null) return override;
  final uri = Uri.parse(baseUrl);
  if (uri.scheme != 'https') {
    return http.Client();
  }
  if (pins != null) {
    return createPinnedHttpClient(pins);
  }
  if (kReleaseMode) {
    throw TlsPinException(
      'PIN_REQUIRED',
      'HTTPS node requires SPKI primary+backup pins (TASK-090)',
    );
  }
  return http.Client();
}
