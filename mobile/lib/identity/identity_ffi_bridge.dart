import 'dart:typed_data';

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';

import 'sealed_identity_store.dart';

/// Dart ↔ Rust identity FFI surface (`_config/ffi-flutter-identity.md`).
///
/// Production: [NativeIdentityFfi] MethodChannel into `sovereign-crypto`.
/// [FixtureIdentityFfi] is debug/test only (TASK-087) — never a silent release fallback.
abstract class IdentityFfiBridge {
  /// Generate identity; returns public id + sealed blob (Rust seal with PIN).
  Future<({String publicId, Uint8List sealedBlob})> generateAndSeal(String pin);

  /// Unseal sealed blob with PIN → public id (Rust AEAD).
  Future<String> unseal(Uint8List sealedBlob, String pin);

  /// App entry wiring (TASK-087): native channel; fixture fallback only in debug.
  static IdentityFfiBridge forApp() {
    return NativeIdentityFfi(
      fallback: kDebugMode ? FixtureIdentityFfi() : null,
    );
  }
}

/// MethodChannel production bridge (`sovereign.identity`) — TASK-087 / FEAT-087.
///
/// When [fallback] is null (release), [MissingPluginException] fails closed.
class NativeIdentityFfi implements IdentityFfiBridge {
  NativeIdentityFfi({
    this.channel = const MethodChannel('sovereign.identity'),
    this.fallback,
  });

  final MethodChannel channel;

  /// Debug/test only. Must be null in release builds.
  final IdentityFfiBridge? fallback;

  @override
  Future<({String publicId, Uint8List sealedBlob})> generateAndSeal(
    String pin,
  ) async {
    try {
      final out = await channel.invokeMethod<Map<dynamic, dynamic>>(
        'generate_and_seal',
        {'pin': pin},
      );
      if (out == null) {
        throw IdentityStoreException('AEAD_FAILED', 'Unlock failed');
      }
      final publicId = out['public_id'] as String?;
      final sealed = out['sealed_blob'];
      if (publicId == null || sealed is! List) {
        throw IdentityStoreException('AEAD_FAILED', 'Unlock failed');
      }
      return (
        publicId: publicId,
        sealedBlob: Uint8List.fromList(sealed.cast<int>()),
      );
    } on MissingPluginException {
      if (fallback != null) {
        return fallback!.generateAndSeal(pin);
      }
      throw IdentityStoreException(
        'NATIVE_MISSING',
        'Native crypto unavailable',
      );
    } on PlatformException catch (e) {
      throw IdentityStoreException(
        e.code.isEmpty ? 'AEAD_FAILED' : e.code,
        'Unlock failed',
      );
    }
  }

  @override
  Future<String> unseal(Uint8List sealedBlob, String pin) async {
    try {
      final out = await channel.invokeMethod<String>('unseal', {
        'sealed_blob': sealedBlob,
        'pin': pin,
      });
      if (out == null || out.isEmpty) {
        throw IdentityStoreException('AEAD_FAILED', 'Unlock failed');
      }
      return out;
    } on MissingPluginException {
      if (fallback != null) {
        return fallback!.unseal(sealedBlob, pin);
      }
      throw IdentityStoreException(
        'NATIVE_MISSING',
        'Native crypto unavailable',
      );
    } on PlatformException catch (e) {
      throw IdentityStoreException(
        e.code.isEmpty ? 'AEAD_FAILED' : e.code,
        'Unlock failed',
      );
    }
  }
}

/// Deterministic fixture bridge for CI / unit tests (no Dart crypto).
///
/// Produces opaque sealed-looking blobs; **not** a substitute for Rust AEAD.
/// Forbidden as a silent release fallback (TASK-087).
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
