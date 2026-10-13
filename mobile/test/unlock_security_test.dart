import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/identity/identity_ffi_bridge.dart';
import 'package:sovereignchat/identity/memory_sealed_store.dart';
import 'package:sovereignchat/security/biometric_gate.dart';
import 'package:sovereignchat/security/device_integrity.dart';
import 'package:sovereignchat/security/unlock_controller.dart';
import 'package:sovereignchat/security/unlock_screen.dart';

void main() {
  testWidgets('integrity fail shows blocked UX', (tester) async {
    final controller = UnlockController(
      integrity: FixtureIntegrityChecker(
        verdict: const IntegrityVerdict(
          status: IntegrityStatus.compromised,
          reason: 'Root indicators present',
        ),
      ),
      biometric: FixtureBiometricGate(),
      ffi: FixtureIdentityFfi(),
    );

    await tester.pumpWidget(
      MaterialApp(
        home: UnlockScreen(
          controller: controller,
          store: MemorySealedStore(),
          useSecureStore: false,
          onUnlocked: (_) {},
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byKey(const Key('integrity-fail-screen')), findsOneWidget);
    expect(find.text('Device not trusted'), findsOneWidget);
    expect(find.textContaining('Root indicators'), findsOneWidget);
  });

  testWidgets('biometric then PIN unlocks sealed identity', (tester) async {
    final store = MemorySealedStore();
    final ffi = FixtureIdentityFfi();
    final created = await ffi.generateAndSeal('1234');
    await store.save(created.publicId, created.sealedBlob);

    final controller = UnlockController(
      integrity: FixtureIntegrityChecker(),
      biometric: FixtureBiometricGate(),
      ffi: ffi,
    );

    String? unlocked;
    await tester.pumpWidget(
      MaterialApp(
        home: UnlockScreen(
          controller: controller,
          store: store,
          publicId: created.publicId,
          useSecureStore: false,
          onUnlocked: (id) => unlocked = id,
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byKey(const Key('unlock-biometric')), findsOneWidget);
    await tester.tap(find.byKey(const Key('unlock-biometric')));
    await tester.pumpAndSettle();
    expect(find.textContaining('Biometric OK'), findsOneWidget);

    await tester.enterText(find.byKey(const Key('unlock-pin')), '1234');
    await tester.tap(find.byKey(const Key('unlock-pin-submit')));
    await tester.pumpAndSettle();

    expect(unlocked, FixtureIdentityFfi.fixturePublicId);
  });

  testWidgets('PIN fallback when biometric unavailable', (tester) async {
    final store = MemorySealedStore();
    final ffi = FixtureIdentityFfi();
    final created = await ffi.generateAndSeal('9999');
    await store.save(created.publicId, created.sealedBlob);

    final controller = UnlockController(
      integrity: FixtureIntegrityChecker(),
      biometric: FixtureBiometricGate(
        availabilityValue: BiometricAvailability.unavailable,
      ),
      ffi: ffi,
    );

    String? unlocked;
    await tester.pumpWidget(
      MaterialApp(
        home: UnlockScreen(
          controller: controller,
          store: store,
          publicId: created.publicId,
          useSecureStore: false,
          onUnlocked: (id) => unlocked = id,
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byKey(const Key('unlock-biometric')), findsNothing);
    await tester.enterText(find.byKey(const Key('unlock-pin')), '9999');
    await tester.tap(find.byKey(const Key('unlock-pin-submit')));
    await tester.pumpAndSettle();
    expect(unlocked, FixtureIdentityFfi.fixturePublicId);
  });
}
