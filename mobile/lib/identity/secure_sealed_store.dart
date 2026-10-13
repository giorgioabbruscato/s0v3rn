import 'dart:convert';
import 'dart:typed_data';

import 'package:flutter_secure_storage/flutter_secure_storage.dart';

import 'sealed_identity_store.dart';

/// Keychain (iOS) / Keystore-backed (Android) sealed-blob store (FEAT-051 / ADR-001).
///
/// Stores **opaque sealed bytes only** — never PIN, mnemonic, or plaintext keys.
/// Soft gap: seal/unseal cryptography remains in Rust FFI (`IdentityFfiBridge`).
class SecureSealedStore implements SealedIdentityStore {
  SecureSealedStore({FlutterSecureStorage? storage})
      : _storage = storage ??
            const FlutterSecureStorage(
              aOptions: AndroidOptions(),
              iOptions: IOSOptions(
                accessibility: KeychainAccessibility.first_unlock_this_device,
              ),
            );

  final FlutterSecureStorage _storage;

  static String _key(String publicId) => 'sov.sealed.$publicId';

  @override
  Future<void> save(String publicId, Uint8List sealedBlob) async {
    if (publicId.isEmpty || sealedBlob.isEmpty) {
      throw IdentityStoreException('BACKEND', 'Keystore unavailable');
    }
    try {
      await _storage.write(
        key: _key(publicId),
        value: base64Encode(sealedBlob),
      );
    } on Object {
      throw IdentityStoreException('BACKEND', 'Keystore unavailable');
    }
  }

  @override
  Future<Uint8List> load(String publicId) async {
    try {
      final v = await _storage.read(key: _key(publicId));
      if (v == null || v.isEmpty) {
        throw IdentityStoreException('NOT_FOUND', 'No saved identity');
      }
      return Uint8List.fromList(base64Decode(v));
    } on IdentityStoreException {
      rethrow;
    } on Object {
      throw IdentityStoreException('BACKEND', 'Keystore unavailable');
    }
  }

  @override
  Future<void> delete(String publicId) async {
    try {
      await _storage.delete(key: _key(publicId));
    } on Object {
      throw IdentityStoreException('BACKEND', 'Keystore unavailable');
    }
  }
}
