import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/verification/qr_payload.dart';
import 'package:sovereignchat/verification/rust_vector_bridge.dart';
import 'package:sovereignchat/verification/verification_screen.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  testWidgets('rust golden vectors verify across simulated devices', (tester) async {
    final json = await rootBundle.loadString('assets/safety_vectors.json');
    final bridge = RustVectorVerificationBridge.fromJsonString(json);
    final vector = bridge.vector;

    // Device A view
    await tester.pumpWidget(
      MaterialApp(
        home: VerificationScreen(
          localVerifyingKey: vector.localVk,
          bridge: bridge,
          initialPeerKey: vector.peerVk,
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('status-verified')), findsOneWidget);
    expect(find.text(vector.digits), findsOneWidget);
    for (var i = 0; i < vector.emoji.length; i++) {
      expect(find.text(vector.emoji[i]), findsWidgets);
    }

    // Device B (keys swapped) — must show the same digits
    await tester.pumpWidget(
      MaterialApp(
        home: VerificationScreen(
          localVerifyingKey: vector.peerVk,
          bridge: bridge,
          initialPeerKey: vector.localVk,
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('status-verified')), findsOneWidget);
    expect(find.text(vector.digits), findsOneWidget);

    // QR path using vector peer key
    final payload = QrPayload.encodeVerifyingKey(vector.peerVk);
    expect(QrPayload.decodeVerifyingKey(payload), vector.peerVk);
    expect(jsonDecode(json)['pair_id'], 'alice-bob-v1');
  });
}
