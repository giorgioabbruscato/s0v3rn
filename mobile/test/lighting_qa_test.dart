import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:qr_flutter/qr_flutter.dart';
import 'package:sovereignchat/verification/lighting_qa.dart';
import 'package:sovereignchat/verification/qr_payload.dart';

void main() {
  final peer = Uint8List.fromList(List<int>.generate(32, (i) => 100 + i));

  test('CI proxy bright decode meets <3s good-lighting budget', () {
    final row = LightingQaMatrix.runCiProxyBright(peer);
    expect(row.decoded, isTrue);
    expect(row.condition, LightingCondition.brightIndoor);
    expect(row.source, 'ci-proxy');
    expect(row.meetsGoodLightingBudget, isTrue);
    expect(
      row.decodeLatency,
      lessThan(LightingQaMatrix.goodLightingBudget),
    );
  });

  test('CI proxy matrix covers bright/dim/glare without PII fields', () {
    final rows = LightingQaMatrix.runCiProxyMatrix(peer);
    expect(rows.map((r) => r.condition), [
      LightingCondition.brightIndoor,
      LightingCondition.dim,
      LightingCondition.glareOutdoor,
    ]);
    for (final row in rows) {
      expect(row.decoded, isTrue);
      expect(row.source, 'ci-proxy');
      expect(row.toMarkdownRow().toLowerCase(), isNot(contains('face')));
      expect(row.toMarkdownRow().toLowerCase(), isNot(contains('phone')));
    }
    final md = LightingQaMatrix.toMarkdownReport(rows);
    expect(md, contains('brightIndoor'));
    expect(md, contains('dim'));
    expect(md, contains('glareOutdoor'));
  });

  testWidgets('QR widget remains painted under dim and glare ColorFilters',
      (tester) async {
    final payload = QrPayload.encodeVerifyingKey(peer);

    Future<void> pumpWithFilter(List<double> matrix) async {
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: ColorFiltered(
              colorFilter: ColorFilter.matrix(matrix),
              child: QrImageView(
                key: const Key('lighting-qa-qr'),
                data: payload,
                size: 200,
              ),
            ),
          ),
        ),
      );
      await tester.pump();
      expect(find.byKey(const Key('lighting-qa-qr')), findsOneWidget);
    }

    // Identity (bright)
    await pumpWithFilter(<double>[
      1, 0, 0, 0, 0,
      0, 1, 0, 0, 0,
      0, 0, 1, 0, 0,
      0, 0, 0, 1, 0,
    ]);

    // Dim: scale RGB toward black
    await pumpWithFilter(<double>[
      0.35, 0, 0, 0, 0,
      0, 0.35, 0, 0, 0,
      0, 0, 0.35, 0, 0,
      0, 0, 0, 1, 0,
    ]);

    // Glare: boost brightness / wash toward white
    await pumpWithFilter(<double>[
      1.4, 0, 0, 0, 40,
      0, 1.4, 0, 0, 40,
      0, 0, 1.4, 0, 40,
      0, 0, 0, 1, 0,
    ]);
  });
}
