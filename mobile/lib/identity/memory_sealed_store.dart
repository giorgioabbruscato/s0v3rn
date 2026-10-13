import 'dart:typed_data';

import 'sealed_identity_store.dart';

/// In-memory sealed blob store for unit tests / CI (not production).
class MemorySealedStore implements SealedIdentityStore {
  final Map<String, Uint8List> _blobs = {};

  @override
  Future<void> save(String publicId, Uint8List sealedBlob) async {
    if (publicId.isEmpty) {
      throw IdentityStoreException('BACKEND', 'Keystore unavailable');
    }
    _blobs[publicId] = Uint8List.fromList(sealedBlob);
  }

  @override
  Future<Uint8List> load(String publicId) async {
    final blob = _blobs[publicId];
    if (blob == null) {
      throw IdentityStoreException('NOT_FOUND', 'No saved identity');
    }
    return Uint8List.fromList(blob);
  }

  @override
  Future<void> delete(String publicId) async {
    _blobs.remove(publicId);
  }
}
