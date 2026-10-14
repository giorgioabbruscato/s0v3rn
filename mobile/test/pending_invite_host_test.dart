import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/chat/conversation_service.dart';
import 'package:sovereignchat/chat/conversation_store.dart';
import 'package:sovereignchat/chat/message_crypto_bridge.dart';
import 'package:sovereignchat/invite/deep_link_router.dart';
import 'package:sovereignchat/invite/pending_invite_host.dart';

void main() {
  tearDown(DeepLinkRouter.clear);

  testWidgets('pending invite shows confirm — no silent add', (tester) async {
    DeepLinkRouter.capture('https://invite.sovereign.chat/u/Sov_peer');
    final service = ConversationService(
      store: MemoryConversationStore(),
      crypto: FixtureMessageCryptoBridge(),
      transport: FixtureConversationTransport(),
    );

    await tester.pumpWidget(
      MaterialApp(
        home: PendingInviteHost(
          localPublicId: 'Sov_me',
          conversationService: service,
          child: const Scaffold(body: Text('home')),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byKey(const Key('pending-invite-confirm')), findsOneWidget);
    expect(await service.listConversations(), isEmpty);

    await tester.tap(find.byKey(const Key('pending-invite-dismiss')));
    await tester.pumpAndSettle();
    expect(DeepLinkRouter.peek(), isNull);
    expect(await service.listConversations(), isEmpty);
  });

  testWidgets('continue opens add-contact prefilled; still needs Start chat', (
    tester,
  ) async {
    DeepLinkRouter.capture('sovereign://u/Sov_peer');
    final service = ConversationService(
      store: MemoryConversationStore(),
      crypto: FixtureMessageCryptoBridge(),
      transport: FixtureConversationTransport(),
    );

    await tester.pumpWidget(
      MaterialApp(
        home: PendingInviteHost(
          localPublicId: 'Sov_me',
          conversationService: service,
          child: const Scaffold(body: Text('home')),
        ),
      ),
    );
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const Key('pending-invite-continue')));
    await tester.pumpAndSettle();

    expect(find.byKey(const Key('add-contact')), findsOneWidget);
    expect(find.text('Sov_peer'), findsWidgets);
    expect(await service.listConversations(), isEmpty);

    await tester.tap(find.byKey(const Key('add-contact-confirm')));
    await tester.pumpAndSettle();
    expect(await service.listConversations(), hasLength(1));
  });
}
