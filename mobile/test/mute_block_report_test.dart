import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/push/push_payload.dart';
import 'package:sovereignchat/safety/conversation_safety_sheet.dart';
import 'package:sovereignchat/safety/mute_block_store.dart';

void main() {
  test('mute block report store policies', () {
    final store = MuteBlockStore();
    store.mute('c1');
    expect(store.isMuted('c1'), isTrue);
    store.block('Sov_spam');
    expect(store.canStartChat('Sov_spam'), isFalse);
    store.report(peerId: 'Sov_spam', conversationId: 'c1');
    expect(store.reports, hasLength(1));
    expect(store.reports.single.peerId, 'Sov_spam');

    final policy = PushNotifyPolicy(mutedConversationIds: store.mutedConversations);
    expect(policy.shouldNotify('c1'), isFalse);
  });

  testWidgets('safety sheet mute/block/report actions', (tester) async {
    final store = MuteBlockStore();
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: Builder(
            builder: (context) {
              return TextButton(
                key: const Key('open-safety'),
                onPressed: () {
                  showModalBottomSheet<void>(
                    context: context,
                    builder: (_) => ConversationSafetySheet(
                      store: store,
                      conversationId: 'c1',
                      peerId: 'Sov_x',
                    ),
                  );
                },
                child: const Text('open'),
              );
            },
          ),
        ),
      ),
    );
    await tester.tap(find.byKey(const Key('open-safety')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const Key('safety-mute')));
    await tester.pumpAndSettle();
    expect(store.isMuted('c1'), isTrue);

    await tester.tap(find.byKey(const Key('open-safety')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const Key('safety-block')));
    await tester.pumpAndSettle();
    expect(store.isBlocked('Sov_x'), isTrue);

    await tester.tap(find.byKey(const Key('open-safety')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const Key('safety-report')));
    await tester.pumpAndSettle();
    expect(store.reports, hasLength(1));
  });
}
