import 'dart:typed_data';

/// Error codes aligned with `_config/ffi-flutter-identity.md` (safe messages only).
class IdentityStoreException implements Exception {
  IdentityStoreException(this.code, this.message);

  /// Machine code: `NOT_FOUND`, `BACKEND`, …
  final String code;

  /// User-safe message — never PIN, mnemonic, or blob hex.
  final String message;

  @override
  String toString() => 'IdentityStoreException($code)';
}

/// Persist **opaque sealed identity blobs** only (ADR-001 / FEAT-051).
///
/// Cryptography stays in Rust. Dart never seals/unseals; it only stores bytes
/// already produced by FFI (`identity_seal_with_pin`).
abstract class SealedIdentityStore {
  /// Save or overwrite sealed blob for [publicId].
  Future<void> save(String publicId, Uint8List sealedBlob);

  /// Load sealed blob for [publicId].
  ///
  /// Throws [IdentityStoreException] with `NOT_FOUND` when missing.
  Future<Uint8List> load(String publicId);

  /// Delete sealed blob (idempotent).
  Future<void> delete(String publicId);
}
