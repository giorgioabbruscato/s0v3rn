import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/verification/models.dart';
import 'package:sovereignchat/verification/qr_payload.dart';
import 'package:sovereignchat/verification/qr_scan_session.dart';
import 'package:sovereignchat/verification/safety_number_view.dart';
import 'package:sovereignchat/verification/status_chip.dart';
import 'package:sovereignchat/verification/verification_screen.dart';
import 'package:sovereignchat/verification/video_verify_mockup.dart';

void main() {
  final local = Uint8List.fromList(List<int>.generate(32, (i) => i));
  final peer = Uint8List.fromList(List<int>.generate(32, (i) => 100 + i));

  test('qr scan session decodes sovvk1 payload', () {
    final encoded = QrPayload.encodeVerifyingKey(peer);
    expect(QrScanSession.keyFromPayload(encoded), peer);
    expect(QrScanSession.keyFromPayload('not-a-sov-qr'), isNull);
  });

  test('qr payload round-trip', () {
    final encoded = QrPayload.encodeVerifyingKey(local);
    expect(encoded.startsWith(QrPayload.prefix), isTrue);
    final decoded = QrPayload.decodeVerifyingKey(encoded);
    expect(decoded, local);
    expect(QrPayload.decodeVerifyingKey('garbage'), isNull);
  });

  test('safety number data well-formed check', () {
    const ok = SafetyNumberData(
      emoji: ['a', 'b', 'c', 'd', 'e', 'f'],
      digits: '1234',
    );
    expect(ok.isWellFormed, isTrue);
    const bad = SafetyNumberData(emoji: ['a'], digits: '12');
    expect(bad.isWellFormed, isFalse);
  });

  testWidgets('emoji and digits visible on small screen', (tester) async {
    tester.view.physicalSize = const Size(320, 568);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.resetPhysicalSize);

    const data = SafetyNumberData(
      emoji: ['😀', '🔒', '🦊', '🌙', '⚡', '🎯'],
      digits: '4242',
    );
    await tester.pumpWidget(
      const MaterialApp(home: Scaffold(body: SafetyNumberView(data: data))),
    );
    expect(find.byKey(const Key('safety-emoji-0')), findsOneWidget);
    expect(find.byKey(const Key('safety-emoji-5')), findsOneWidget);
    expect(find.byKey(const Key('safety-digits')), findsOneWidget);
    expect(find.text('4242'), findsOneWidget);
  });

  testWidgets('status chips for all states', (tester) async {
    for (final status in VerificationStatus.values) {
      await tester.pumpWidget(
        MaterialApp(home: Scaffold(body: StatusChip(status: status))),
      );
      expect(find.byKey(Key('status-${status.name}')), findsOneWidget);
    }
  });

  testWidgets('verification screen verifies matching peer', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        home: VerificationScreen(
          localVerifyingKey: local,
          bridge: FixtureVerificationBridge(),
          initialPeerKey: local,
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('status-verified')), findsOneWidget);
    expect(find.byKey(const Key('local-qr')), findsOneWidget);
  });

  testWidgets('simulate scan updates status', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        home: VerificationScreen(
          localVerifyingKey: local,
          bridge: FixtureVerificationBridge(),
          onSimulateScan: () async => peer,
          useLiveCamera: false,
        ),
      ),
    );
    expect(find.byKey(const Key('status-pending')), findsOneWidget);
    await tester.tap(find.byKey(const Key('btn-simulate-scan')));
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('status-verified')), findsOneWidget);
  });

  testWidgets('scan session injection updates status (simulate→plugin path)',
      (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        home: VerificationScreen(
          localVerifyingKey: local,
          bridge: FixtureVerificationBridge(),
          scanSession: QrScanSession.simulate(() async => peer),
          useLiveCamera: false,
        ),
      ),
    );
    await tester.tap(find.byKey(const Key('btn-simulate-scan')));
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('status-verified')), findsOneWidget);
  });

  testWidgets('video mockup navigates', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        home: VerificationScreen(
          localVerifyingKey: local,
          bridge: FixtureVerificationBridge(),
        ),
      ),
    );
    await tester.tap(find.byKey(const Key('btn-video-mockup')));
    await tester.pumpAndSettle();
    expect(find.byType(VideoVerifyMockupScreen), findsOneWidget);
    expect(find.byKey(const Key('video-mockup-body')), findsOneWidget);
  });

  testWidgets('qr payload input applies peer key', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        home: VerificationScreen(
          localVerifyingKey: local,
          bridge: FixtureVerificationBridge(),
        ),
      ),
    );
    final payload = QrPayload.encodeVerifyingKey(peer);
    await tester.enterText(find.byKey(const Key('qr-payload-input')), payload);
    await tester.testTextInput.receiveAction(TextInputAction.done);
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('status-verified')), findsOneWidget);
  });

  testWidgets('mismatch status when bridge disagrees', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        home: VerificationScreen(
          localVerifyingKey: local,
          bridge: MismatchVerificationBridge(),
          initialPeerKey: peer,
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('status-mismatch')), findsOneWidget);
  });
}
