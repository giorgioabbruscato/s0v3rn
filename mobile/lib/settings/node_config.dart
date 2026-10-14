/// Self-host node URL configuration (FEAT-077).
///
/// Example:
/// ```dart
/// final cfg = NodeConfig.parse('https://node.example:8443');
/// ```
///
/// Errors: INVALID_URL, INSECURE_HTTP, HEALTH_FAILED.
///
/// Security: operators see ciphertext only — UI must not imply admin plaintext.
class NodeConfig {
  const NodeConfig({
    required this.baseUrl,
    required this.allowInsecureHttp,
  });

  final String baseUrl;
  final bool allowInsecureHttp;

  static NodeConfig? parse(String raw, {bool acknowledgeInsecureHttp = false}) {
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
      return NodeConfig(baseUrl: s, allowInsecureHttp: true);
    }
    return NodeConfig(baseUrl: s, allowInsecureHttp: false);
  }
}

/// Health probe result for settings UI.
class NodeHealth {
  const NodeHealth({required this.ok, this.message});
  final bool ok;
  final String? message;
}

abstract class NodeHealthClient {
  Future<NodeHealth> check(String baseUrl);
}

class FixtureNodeHealthClient implements NodeHealthClient {
  FixtureNodeHealthClient({this.ok = true});
  bool ok;

  @override
  Future<NodeHealth> check(String baseUrl) async {
    if (!ok) {
      return const NodeHealth(ok: false, message: 'Health check failed');
    }
    return const NodeHealth(ok: true, message: 'Healthy');
  }
}

/// In-memory prefs for CI (production: sealed/local prefs).
class NodeConfigStore {
  NodeConfig? current;

  void save(NodeConfig config) => current = config;
}
