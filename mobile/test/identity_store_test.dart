import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/identity/identity_ffi_bridge.dart';
import 'package:sovereignchat/identity/memory_sealed_store.dart';
import 'package:sovereignchat/identity/sealed_identity_store.dart';

void main() {
  test('seal → save → load → unseal round-trip (fixture FFI + memory store)',
      () async {
    final store = MemorySealedStore();
    final session = IdentitySession(ffi: FixtureIdentityFfi(), store: store);
    final id = await session.createAndPersist('1234');
    expect(id, FixtureIdentityFfi.fixturePublicId);

    final restored = await session.restore('1234', id);
    expect(restored, id);

    final blob = await store.load(id);
    expect(blob.length, greaterThan(8));
  });

  test('missing identity → NOT_FOUND', () async {
    final store = MemorySealedStore();
    expect(
      () => store.load('Sov_missing'),
      throwsA(
        isA<IdentityStoreException>().having((e) => e.code, 'code', 'NOT_FOUND'),
      ),
    );
  });

  test('wrong pin → AEAD_FAILED', () async {
    final ffi = FixtureIdentityFfi();
    final sealed = Uint8List.fromList([0, 1, 2, 3]);
    expect(
      () => ffi.unseal(sealed, '1234'),
      throwsA(
        isA<IdentityStoreException>()
            .having((e) => e.code, 'code', 'AEAD_FAILED'),
      ),
    );
  });
}
