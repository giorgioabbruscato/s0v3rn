import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/identity/identity_ffi_bridge.dart';
import 'package:sovereignchat/identity/memory_sealed_store.dart';
import 'package:sovereignchat/security/biometric_gate.dart';
import 'package:sovereignchat/security/device_integrity.dart';
import 'package:sovereignchat/security/unlock_controller.dart';
import 'package:sovereignchat/security/unlock_screen.dart';

void main() {
  test('standard policy: unknown requires ack, not blocked', () {
    final v = IntegrityPolicy.standard.apply(
      IntegrityStatus.unknown,
      reason: 'plugin missing',
    );
    expect(v.isBlocked, isFalse);
    expect(v.requiresAcknowledgment, isTrue);
    expect(v.status, IntegrityStatus.unknown);
  });

  test('highRisk policy: unknown is blocked', () {
    final v = IntegrityPolicy.highRisk.apply(
      IntegrityStatus.unknown,
      reason: 'plugin missing',
    );
    expect(v.isBlocked, isTrue);
    expect(v.requiresAcknowledgment, isFalse);
  });

  test('lab policy: unknown allowed without ack', () {
    final v = IntegrityPolicy.lab.apply(IntegrityStatus.unknown);
    expect(v.isBlocked, isFalse);
    expect(v.requiresAcknowledgment, isFalse);
  });

  test('compromised always blocked', () {
    for (final p in [
      IntegrityPolicy.standard,
      IntegrityPolicy.highRisk,
      IntegrityPolicy.lab,
    ]) {
      final v = p.apply(IntegrityStatus.compromised, reason: 'rooted');
      expect(v.isBlocked, isTrue, reason: p.kind.name);
    }
  });

  test('HostIntegrityChecker applies highRisk on missing plugin', () async {
    final checker = HostIntegrityChecker(
      policy: IntegrityPolicy.highRisk,
      channelInvoke: (m, [a]) async {
        throw MissingPluginException('no plugin');
      },
    );
    final v = await checker.check();
    expect(v.status, IntegrityStatus.unknown);
    expect(v.isBlocked, isTrue);
  });

  test('HostIntegrityChecker maps compromised from plugin', () async {
    final checker = HostIntegrityChecker(
      policy: IntegrityPolicy.standard,
      channelInvoke: (m, [a]) async => {
        'status': 'compromised',
        'reason': 'Root indicators present',
      },
    );
    final v = await checker.check();
    expect(v.status, IntegrityStatus.compromised);
    expect(v.isBlocked, isTrue);
    expect(v.reason, contains('Root'));
  });

  testWidgets('unknown + standard shows ack screen before unlock', (tester) async {
    final controller = UnlockController(
      integrity: FixtureIntegrityChecker(
        verdict: const IntegrityVerdict(
          status: IntegrityStatus.unknown,
          reason: 'Integrity plugin not wired',
          requiresAcknowledgment: true,
        ),
      ),
      biometric: FixtureBiometricGate(
        availabilityValue: BiometricAvailability.unavailable,
      ),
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

    expect(find.byKey(const Key('integrity-unknown-screen')), findsOneWidget);
    expect(find.byKey(const Key('unlock-screen')), findsNothing);

    await tester.tap(find.byKey(const Key('integrity-unknown-ack')));
    await tester.pumpAndSettle();

    expect(find.byKey(const Key('unlock-screen')), findsOneWidget);
  });

  testWidgets('unknown + highRisk shows fail screen', (tester) async {
    final controller = UnlockController(
      integrity: FixtureIntegrityChecker(
        verdict: const IntegrityVerdict(
          status: IntegrityStatus.unknown,
          reason: 'blocked on high-risk',
          isBlocked: true,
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
  });
}
