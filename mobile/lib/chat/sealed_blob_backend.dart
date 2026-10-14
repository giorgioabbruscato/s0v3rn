import 'dart:convert';
import 'dart:typed_data';

import 'package:flutter_secure_storage/flutter_secure_storage.dart';

import '../identity/sovereign_secure_storage.dart';

/// Opaque durable blob backend for sealed chat / safety state (TASK-097).
///
/// Production: OS Keystore / Keychain via [SecureStorageSealedBlobBackend].
/// Native SQLCipher `local.db` (FEAT-047) remains a soft gap — same ciphertext-only
/// schema will move into SQLCipher tables when the Flutter binding lands.
abstract class SealedBlobBackend {
  Future<Uint8List?> read(String key);

  Future<void> write(String key, Uint8List bytes);

  Future<void> delete(String key);
}

/// In-memory backend for unit tests.
class MemorySealedBlobBackend implements SealedBlobBackend {
  final Map<String, Uint8List> _data = {};

  /// Raw UTF-8 snapshot for negative plaintext greps (tests).
  String? utf8Snapshot(String key) {
    final b = _data[key];
    if (b == null) return null;
    return utf8.decode(b);
  }

  @override
  Future<Uint8List?> read(String key) async {
    final v = _data[key];
    if (v == null) return null;
    return Uint8List.fromList(v);
  }

  @override
  Future<void> write(String key, Uint8List bytes) async {
    _data[key] = Uint8List.fromList(bytes);
  }

  @override
  Future<void> delete(String key) async {
    _data.remove(key);
  }
}

/// Keystore / Keychain-backed sealed blobs (MASVS-STORAGE-1).
class SecureStorageSealedBlobBackend implements SealedBlobBackend {
  SecureStorageSealedBlobBackend({FlutterSecureStorage? storage})
      : _storage = storage ?? SovereignSecureStorage.create();

  final FlutterSecureStorage _storage;

  @override
  Future<Uint8List?> read(String key) async {
    final v = await _storage.read(key: key);
    if (v == null || v.isEmpty) return null;
    return Uint8List.fromList(base64Decode(v));
  }

  @override
  Future<void> write(String key, Uint8List bytes) async {
    await _storage.write(key: key, value: base64Encode(bytes));
  }

  @override
  Future<void> delete(String key) async {
    await _storage.delete(key: key);
  }
}

/// FEAT-047 client local DB policy mirror (SQLCipher soft gap on mobile).
class ClientLocalDbPolicy {
  const ClientLocalDbPolicy({
    this.filename = 'local.db',
    this.requireSqlcipher = true,
  });

  /// Relative filename under Android `databases/` / iOS Documents when SQLCipher lands.
  final String filename;

  /// Mandatory encryption at rest — no plaintext production fallback.
  final bool requireSqlcipher;

  static const current = ClientLocalDbPolicy();
}
