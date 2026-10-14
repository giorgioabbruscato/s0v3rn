import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/chat/conversation_models.dart';
import 'package:sovereignchat/chat/message_crypto_bridge.dart';
import 'package:sovereignchat/identity/identity_ffi_bridge.dart';
import 'package:sovereignchat/identity/sealed_identity_store.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  group('TASK-087 fail-closed (no fixture fallback)', () {
    test('NativeIdentityFfi throws NATIVE_MISSING without plugin', () async {
      final ffi = NativeIdentityFfi(fallback: null);
      expect(
        () => ffi.generateAndSeal('1234'),
        throwsA(
          isA<IdentityStoreException>().having(
            (e) => e.code,
            'code',
            'NATIVE_MISSING',
          ),
        ),
      );
    });

    test('NativeMessageCryptoBridge refuses seal without plugin', () async {
      final crypto = NativeMessageCryptoBridge(fallback: null);
      expect(
        () => crypto.seal('c1', Uint8List.fromList([1, 2, 3])),
        throwsA(
          isA<ConversationException>().having(
            (e) => e.code,
            'code',
            ConversationErrorCode.nativeMissing,
          ),
        ),
      );
    });

    test('debug-style fallback still works when injected', () async {
      final ffi = NativeIdentityFfi(fallback: FixtureIdentityFfi());
      final out = await ffi.generateAndSeal('1234');
      expect(out.publicId, FixtureIdentityFfi.fixturePublicId);
    });
  });
}
