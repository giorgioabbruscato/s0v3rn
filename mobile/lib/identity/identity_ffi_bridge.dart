import 'dart:typed_data';

import 'sealed_identity_store.dart';

/// Dart ↔ Rust identity FFI surface (`_config/ffi-flutter-identity.md`).
///
/// Production: native MethodChannel / flutter_rust_bridge into `sovereign-crypto`
/// + `IdentityKeyStore`. Soft gap (M5): [FixtureIdentityFfi] proves store wiring
/// without shipping a compiled cdylib in this beta.
abstract class IdentityFfiBridge {
  /// Generate identity; returns public id + sealed blob (Rust seal with PIN).
  Future<({String publicId, Uint8List sealedBlob})> generateAndSeal(String pin);

  /// Unseal sealed blob with PIN → public id (Rust AEAD).
  Future<String> unseal(Uint8List sealedBlob, String pin);
}

/// Deterministic fixture bridge for CI / unit tests (no Dart crypto).
///
/// Produces opaque sealed-looking blobs; **not** a substitute for Rust AEAD.
/// Soft gap: replace with native FFI before claiming production-grade unlock.
class FixtureIdentityFfi implements IdentityFfiBridge {
  static const String fixturePublicId = 'Sov_m5_fixture';

  @override
  Future<({String publicId, Uint8List sealedBlob})> generateAndSeal(
    String pin,
  ) async {
    if (pin.length < 4) {
      throw IdentityStoreException('AEAD_FAILED', 'Unlock failed');
    }
    // Opaque marker bytes only — never a real key. Length mirrors sealed envelope.
    final sealed = Uint8List.fromList([
      0x53, // 'S'
      0x45, // 'E'
      0x41, // 'A'
      0x4c, // 'L'
      ...List<int>.generate(28, (i) => (i + pin.length) & 0xff),
    ]);
    return (publicId: fixturePublicId, sealedBlob: sealed);
  }

  @override
  Future<String> unseal(Uint8List sealedBlob, String pin) async {
    if (pin.length < 4 ||
        sealedBlob.length < 4 ||
        sealedBlob[0] != 0x53 ||
        sealedBlob[1] != 0x45) {
      throw IdentityStoreException('AEAD_FAILED', 'Unlock failed');
    }
    return fixturePublicId;
  }
}

/// Round-trip helper: seal → OS store → load → unseal (FEAT-051 acceptance path).
class IdentitySession {
  IdentitySession({
    required this.ffi,
    required this.store,
  });

  final IdentityFfiBridge ffi;
  final SealedIdentityStore store;

  String? publicId;

  /// Create identity, persist sealed blob, retain public id.
  Future<String> createAndPersist(String pin) async {
    final out = await ffi.generateAndSeal(pin);
    await store.save(out.publicId, out.sealedBlob);
    publicId = out.publicId;
    return out.publicId;
  }

  /// Load from store and unseal (simulates app restart restore).
  Future<String> restore(String pin, String publicId) async {
    final sealed = await store.load(publicId);
    final id = await ffi.unseal(sealed, pin);
    this.publicId = id;
    return id;
  }
}
