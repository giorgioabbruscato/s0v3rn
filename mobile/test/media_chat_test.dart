import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/chat/media/media_bubble.dart';
import 'package:sovereignchat/chat/media/media_models.dart';
import 'package:sovereignchat/chat/media/media_picker_bridge.dart';

void main() {
  test('rejects oversize before upload', () async {
    final bridge = FixtureMediaPickerBridge();
    expect(
      () => bridge.pickAndEncrypt(byteLength: MediaLimits.maxLargeBytes + 1),
      throwsA(
        isA<MediaException>().having((e) => e.code, 'code', 'FILE_TOO_LARGE'),
      ),
    );
  });

  test('fixture pick returns opaque ciphertext envelope', () async {
    final out = await FixtureMediaPickerBridge().pickAndEncrypt(byteLength: 100);
    expect(out.meta.tier, MediaTier.small);
    expect(out.ciphertext.take(4), [0x46, 0x49, 0x4c, 0x45]);
  });

  testWidgets('media bubble shows tier and expired state', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: MediaBubble(
            attachment: const MediaAttachment(
              contentId: 'c1',
              tier: MediaTier.medium,
              byteLength: 2048,
            ),
          ),
        ),
      ),
    );
    expect(find.byKey(const Key('media-bubble-c1')), findsOneWidget);

    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: MediaBubble(
            attachment: const MediaAttachment(
              contentId: 'c2',
              tier: MediaTier.small,
              byteLength: 10,
              expired: true,
            ),
          ),
        ),
      ),
    );
    expect(find.byKey(const Key('media-expired')), findsOneWidget);
  });
}
