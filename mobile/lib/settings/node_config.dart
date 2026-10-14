import 'package:http/http.dart' as http;

import '../network/pinned_http_client.dart';
import '../network/spki_pinning.dart';

/// Self-host node URL configuration (FEAT-077 / TASK-090).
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
/// HTTPS production path requires SPKI primary+backup pins.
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

  static NodeConfig? parse(
    String raw, {
    bool acknowledgeInsecureHttp = false,
    SpkiPinSet? tlsPins,
  }) {
    final s = raw.trim().replaceAll(RegExp(r'/$'), '');
    final uri = Uri.tryParse(s);
    if (uri == null || !uri.hasScheme || uri.host.isEmpty) {
      return null;
    }
    if (uri.scheme != 'http' && uri.scheme != 'https') return null;
    if (uri.scheme == 'http') {
      final local = uri.host == '127.0.0.1' ||
          uri.host == 'localhost' ||
          uri.host == '::1';
      if (!local && !acknowledgeInsecureHttp) return null;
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
