import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/identity/identity_ffi_bridge.dart';
import 'package:sovereignchat/identity/sealed_identity_store.dart';
import 'package:sovereignchat/security/biometric_gate.dart';
import 'package:sovereignchat/security/device_integrity.dart';
import 'package:sovereignchat/security/pin_lockout.dart';
import 'package:sovereignchat/security/unlock_controller.dart';

void main() {
  group('PinLockoutPolicy', () {
    const policy = PinLockoutPolicy();

    test('progressive delays grow then cap before cooldown', () {
      expect(policy.delayAfterFailures(0), Duration.zero);
      expect(policy.delayAfterFailures(1), const Duration(seconds: 1));
      expect(policy.delayAfterFailures(2), const Duration(seconds: 2));
      expect(policy.delayAfterFailures(3), const Duration(seconds: 4));
      expect(policy.delayAfterFailures(9), const Duration(seconds: 300));
    });

    test('max failures trigger cooldown duration', () {
      expect(
        policy.delayAfterFailures(PinLockoutPolicy.maxFailuresBeforeCooldown),
        PinLockoutPolicy.cooldownDuration,
      );
      expect(
        policy.delayAfterFailures(99),
        PinLockoutPolicy.cooldownDuration,
      );
    });
  });

  group('UnlockController PIN lockout', () {
    late MemoryPinAttemptStore store;
    late DateTime now;
    late UnlockController controller;

    setUp(() {
      store = MemoryPinAttemptStore();
      now = DateTime.utc(2026, 10, 15, 12);
      controller = UnlockController(
        integrity: FixtureIntegrityChecker(),
        biometric: FixtureBiometricGate(),
        ffi: _AlwaysFailFfi(),
        attemptStore: store,
        policy: const PinLockoutPolicy(),
        clock: () => now,
      );
    });

    test('N failures block for progressive delay; success resets', () async {
      final sealed = Uint8List.fromList([1, 2, 3]);

      await expectLater(
        controller.unsealWithPin(sealed, 'wrong'),
        throwsA(isA<IdentityStoreException>()),
      );
      var state = await store.load();
      expect(state.failedAttempts, 1);
      expect(
        state.unlockAvailableAtMs,
        now.add(const Duration(seconds: 1)).millisecondsSinceEpoch,
      );

      // Still inside lockout window.
      await expectLater(
        controller.unsealWithPin(sealed, 'wrong'),
        throwsA(
          isA<PinLockoutException>().having(
            (e) => e.code,
            'code',
            'PIN_LOCKED',
          ),
        ),
      );

      // Advance past first backoff; second failure → 2s delay.
      now = now.add(const Duration(seconds: 2));
      await expectLater(
        controller.unsealWithPin(sealed, 'wrong'),
        throwsA(isA<IdentityStoreException>()),
      );
      state = await store.load();
      expect(state.failedAttempts, 2);
      expect(
        state.unlockAvailableAtMs,
        now.add(const Duration(seconds: 2)).millisecondsSinceEpoch,
      );

      // Successful unlock resets.
      final ok = UnlockController(
        integrity: FixtureIntegrityChecker(),
        biometric: FixtureBiometricGate(),
        ffi: FixtureIdentityFfi(),
        attemptStore: store,
        policy: const PinLockoutPolicy(),
        clock: () => now.add(const Duration(seconds: 5)),
      );
      final created = await FixtureIdentityFfi().generateAndSeal('1234');
      final id = await ok.unsealWithPin(created.sealedBlob, '1234');
      expect(id, FixtureIdentityFfi.fixturePublicId);
      expect((await store.load()).isPristine, isTrue);
    });

    test('10 failures apply 15-minute cooldown', () async {
      final sealed = Uint8List.fromList([9]);
      for (var i = 0; i < PinLockoutPolicy.maxFailuresBeforeCooldown; i++) {
        // Skip lockout window between attempts.
        now = now.add(const Duration(hours: 1));
        try {
          await controller.unsealWithPin(sealed, 'x');
        } on IdentityStoreException {
          // expected
        } on PinLockoutException {
          fail('should not be locked between spaced attempts');
        }
      }
      final state = await store.load();
      expect(state.failedAttempts, PinLockoutPolicy.maxFailuresBeforeCooldown);
      expect(
        state.unlockAvailableAtMs,
        now
            .add(PinLockoutPolicy.cooldownDuration)
            .millisecondsSinceEpoch,
      );

      now = now.add(const Duration(minutes: 1));
      await expectLater(
        controller.unsealWithPin(sealed, 'x'),
        throwsA(isA<PinLockoutException>()),
      );
    });

    test('lockout messages never include PIN', () async {
      final sealed = Uint8List.fromList([1]);
      await expectLater(
        controller.unsealWithPin(sealed, 'secret-pin-9999'),
        throwsA(isA<IdentityStoreException>()),
      );
      now = now.add(const Duration(milliseconds: 500));
      try {
        await controller.unsealWithPin(sealed, 'secret-pin-9999');
        fail('expected lockout');
      } on PinLockoutException catch (e) {
        expect(e.message.toLowerCase(), isNot(contains('secret')));
        expect(e.toString(), isNot(contains('secret-pin')));
        expect(e.code, 'PIN_LOCKED');
      }
    });
  });
}

class _AlwaysFailFfi implements IdentityFfiBridge {
  @override
  Future<({String publicId, Uint8List sealedBlob})> generateAndSeal(
    String pin,
  ) async {
    throw IdentityStoreException('AEAD_FAILED', 'Unlock failed');
  }

  @override
  Future<String> unseal(Uint8List sealedBlob, String pin) async {
    throw IdentityStoreException('AEAD_FAILED', 'Unlock failed');
  }
}
