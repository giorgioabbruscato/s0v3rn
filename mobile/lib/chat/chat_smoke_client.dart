import 'dart:convert';
import 'dart:typed_data';

import 'package:http/http.dart' as http;

/// Errors from local-node chat smoke (safe messages; no ciphertext in [message]).
class ChatSmokeException implements Exception {
  ChatSmokeException(this.code, this.message);
  final String code;
  final String message;

  @override
  String toString() => 'ChatSmokeException($code)';
}

/// Minimal 1:1 chat smoke against a local `sovereign-node` REST API (FEAT-051).
///
/// Sends **pre-sealed ciphertext only** (from Rust FFI in production; fixture
/// bytes in CI). Soft gap: full Double Ratchet session FFI is M5 soft SDK —
/// smoke proves store→wire path against a local node, not production session UX.
class ChatSmokeClient {
  ChatSmokeClient({
    required this.baseUrl,
    http.Client? httpClient,
  }) : _http = httpClient ?? http.Client();

  /// e.g. `http://127.0.0.1:8443`
  final String baseUrl;
  final http.Client _http;

  Uri _u(String path) => Uri.parse('${baseUrl.replaceAll(RegExp(r'/$'), '')}$path');

  /// Health probe (node up).
  Future<bool> health() async {
    try {
      final res = await _http.get(_u('/health')).timeout(const Duration(seconds: 5));
      return res.statusCode == 200;
    } on Object {
      return false;
    }
  }

  /// POST encrypted blob to node message store.
  Future<void> sendCiphertext({
    required String messageId,
    required String swarmId,
    required Uint8List ciphertext,
    int ttlSecs = 3600,
  }) async {
    if (ciphertext.isEmpty) {
      throw ChatSmokeException('BACKEND', 'Empty ciphertext');
    }
    final body = jsonEncode({
      'message_id': messageId,
      'swarm_id': swarmId,
      'ciphertext_hex': _hex(ciphertext),
      'ttl_secs': ttlSecs,
    });
    final res = await _http
        .post(
          _u('/api/v1/messages'),
          headers: {'content-type': 'application/json'},
          body: body,
        )
        .timeout(const Duration(seconds: 10));
    if (res.statusCode != 201 && res.statusCode != 200) {
      throw ChatSmokeException('BACKEND', 'Send failed');
    }
  }

  /// GET messages for swarm; returns ciphertext blobs (hex-decoded).
  Future<List<Uint8List>> fetchCiphertexts(String swarmId) async {
    final res = await _http
        .get(_u('/api/v1/messages/by-swarm/$swarmId'))
        .timeout(const Duration(seconds: 10));
    if (res.statusCode != 200) {
      throw ChatSmokeException('BACKEND', 'Fetch failed');
    }
    final list = jsonDecode(res.body) as List<dynamic>;
    final out = <Uint8List>[];
    for (final item in list) {
      final m = item as Map<String, dynamic>;
      final hex = m['ciphertext_hex'] as String? ?? m['ciphertext'] as String?;
      if (hex != null && hex.isNotEmpty) {
        out.add(_unhex(hex));
      } else if (m['ciphertext_b64'] is String) {
        out.add(Uint8List.fromList(base64Decode(m['ciphertext_b64'] as String)));
      }
    }
    return out;
  }

  static String _hex(Uint8List b) =>
      b.map((e) => e.toRadixString(16).padLeft(2, '0')).join();

  static Uint8List _unhex(String h) {
    final clean = h.replaceAll(RegExp(r'\s'), '');
    if (clean.length.isOdd) {
      throw ChatSmokeException('BACKEND', 'Fetch failed');
    }
    final out = Uint8List(clean.length ~/ 2);
    for (var i = 0; i < out.length; i++) {
      out[i] = int.parse(clean.substring(i * 2, i * 2 + 2), radix: 16);
    }
    return out;
  }
}
