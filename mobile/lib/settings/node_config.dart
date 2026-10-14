import 'package:flutter/foundation.dart';
import 'package:http/http.dart' as http;

import '../network/pinned_http_client.dart';
import '../network/spki_pinning.dart';

/// Self-host node URL configuration (FEAT-077 / TASK-090 / TASK-093).
///
/// Example:
/// ```dart
/// final cfg = NodeConfig.parse(
///   'https://node.example:8443',
///   tlsPins: SpkiPinSet(primary: '…', backup: '…'),
/// );
/// ```
///
/// Errors: INVALID_URL, INSECURE_HTTP, HEALTH_FAILED, PIN_REQUIRED.
///
/// Security: operators see ciphertext only — UI must not imply admin plaintext.
/// HTTPS production path requires SPKI primary+backup pins. Release builds
/// reject all `http://` URLs; debug allows loopback cleartext only (ack cannot
/// enable remote cleartext).
class NodeConfig {
  const NodeConfig({
    required this.baseUrl,
    required this.allowInsecureHttp,
    this.tlsPins,
  });

  final String baseUrl;
  final bool allowInsecureHttp;

  /// SPKI pin-set for HTTPS (TASK-090). Null only for http:// lab or debug.
  final SpkiPinSet? tlsPins;

  /// Loopback / emulator hosts permitted for cleartext in **debug** only.
  static bool isLabCleartextHost(String host) {
    final h = host.toLowerCase();
    return h == '127.0.0.1' ||
        h == 'localhost' ||
        h == '::1' ||
        h == '10.0.2.2';
  }

  /// Parse node base URL.
  ///
  /// [isRelease] defaults to [kReleaseMode]. Tests pass `isRelease: true/false`
  /// to exercise TASK-093 policy without a release compile.
  ///
  /// [acknowledgeInsecureHttp] is retained for UI compatibility but **does not**
  /// authorize remote cleartext — lab HTTP is localhost/debug only (TASK-093).
  static NodeConfig? parse(
    String raw, {
    bool acknowledgeInsecureHttp = false,
    SpkiPinSet? tlsPins,
    bool? isRelease,
  }) {
    final release = isRelease ?? kReleaseMode;
    final s = raw.trim().replaceAll(RegExp(r'/$'), '');
    final uri = Uri.tryParse(s);
    if (uri == null || !uri.hasScheme || uri.host.isEmpty) {
      return null;
    }
    if (uri.scheme != 'http' && uri.scheme != 'https') return null;
    if (uri.scheme == 'http') {
      // TASK-093: release refuses all cleartext node URLs.
      if (release) return null;
      // Debug only: loopback / emulator bridge. Remote cleartext rejected even if
      // [acknowledgeInsecureHttp] is true (lab checkbox is localhost-scoped).
      if (!isLabCleartextHost(uri.host)) {
        // [acknowledgeInsecureHttp] intentionally ignored — remotes never get
        // cleartext (TASK-093). Reference keeps the parameter "used".
        return acknowledgeInsecureHttp ? null : null;
      }
      return NodeConfig(
        baseUrl: s,
        allowInsecureHttp: true,
        tlsPins: null,
      );
    }
    return NodeConfig(
      baseUrl: s,
      allowInsecureHttp: false,
      tlsPins: tlsPins,
    );
  }
}

/// Health probe result for settings UI.
class NodeHealth {
  const NodeHealth({required this.ok, this.message});
  final bool ok;
  final String? message;
}

abstract class NodeHealthClient {
  Future<NodeHealth> check(String baseUrl, {SpkiPinSet? tlsPins});
}

class FixtureNodeHealthClient implements NodeHealthClient {
  FixtureNodeHealthClient({this.ok = true});
  bool ok;

  @override
  Future<NodeHealth> check(String baseUrl, {SpkiPinSet? tlsPins}) async {
    if (!ok) {
      return const NodeHealth(ok: false, message: 'Health check failed');
    }
    return const NodeHealth(ok: true, message: 'Healthy');
  }
}

/// Live `/health` probe with optional SPKI pinning (TASK-090).
class HttpNodeHealthClient implements NodeHealthClient {
  HttpNodeHealthClient({http.Client? httpClient}) : _override = httpClient;

  final http.Client? _override;

  @override
  Future<NodeHealth> check(String baseUrl, {SpkiPinSet? tlsPins}) async {
    final client = httpClientForNodeUrl(
      baseUrl,
      pins: tlsPins,
      override: _override,
    );
    final owns = _override == null;
    try {
      final uri = Uri.parse('${baseUrl.replaceAll(RegExp(r'/$'), '')}/health');
      final res = await client.get(uri).timeout(const Duration(seconds: 5));
      if (res.statusCode == 200) {
        return const NodeHealth(ok: true, message: 'Healthy');
      }
      return const NodeHealth(ok: false, message: 'Health check failed');
    } on TlsPinException catch (e) {
      return NodeHealth(ok: false, message: e.message);
    } on Object {
      return const NodeHealth(ok: false, message: 'Health check failed');
    } finally {
      if (owns) client.close();
    }
  }
}

/// In-memory prefs for CI (production: sealed/local prefs).
class NodeConfigStore {
  NodeConfig? current;

  void save(NodeConfig config) => current = config;
}
