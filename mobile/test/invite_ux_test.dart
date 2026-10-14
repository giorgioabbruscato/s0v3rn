import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/chat/conversation_service.dart';
import 'package:sovereignchat/chat/conversation_store.dart';
import 'package:sovereignchat/chat/message_crypto_bridge.dart';
import 'package:sovereignchat/invite/add_contact_screen.dart';
import 'package:sovereignchat/invite/deep_link_router.dart';
import 'package:sovereignchat/invite/invite_id.dart';
import 'package:sovereignchat/invite/invite_share_screen.dart';

void main() {
  test('deep link router capture/consume after unlock', () {
    DeepLinkRouter.clear();
    expect(DeepLinkRouter.capture('sovereign://u/Sov_z'), 'Sov_z');
    expect(DeepLinkRouter.peek(), 'Sov_z');
    expect(DeepLinkRouter.consume(), 'Sov_z');
    expect(DeepLinkRouter.peek(), isNull);
  });

  test('HTTPS App Link capture (primary)', () {
    DeepLinkRouter.clear();
    expect(
      DeepLinkRouter.capture('https://invite.sovereign.chat/u/Sov_https'),
      'Sov_https',
    );
    expect(DeepLinkRouter.consume(), 'Sov_https');
  });

  test('parse Sov_ id and deep link; reject invalid', () {
    expect(InviteId.parse('Sov_alice'), 'Sov_alice');
    expect(InviteId.parse('sovereign://u/Sov_bob'), 'Sov_bob');
    expect(
      InviteId.parse('https://invite.sovereign.chat/u/Sov_bob'),
      'Sov_bob',
    );
    expect(InviteId.parse('  Sov_x  '), 'Sov_x');
    expect(InviteId.parse('not-an-id'), isNull);
    expect(InviteId.parse('sovereign://u/bad'), isNull);
    expect(InviteId.parse('https://invite.sovereign.chat/u/bad'), isNull);
    expect(InviteId.parse('sovvk1:abc'), isNull); // verify QR, not invite
  });

  test('HTTPS invite encode round-trip (primary share)', () {
    final link = InviteId.httpsInviteLink('Sov_carol');
    expect(link, 'https://invite.sovereign.chat/u/Sov_carol');
    expect(InviteId.parse(link), 'Sov_carol');
  });

  test('custom scheme remains secondary', () {
    final link = InviteId.deepLink('Sov_carol');
    expect(link, 'sovereign://u/Sov_carol');
    expect(InviteId.parse(link), 'Sov_carol');
  });

  test('invite QR payload distinct from verifying-key QR', () {
    final qr = InviteId.qrPayload('Sov_dave');
    expect(qr.startsWith('sovid1:'), isTrue);
    expect(InviteId.parse(qr), 'Sov_dave');
    expect(InviteId.parse('sovvk1:AAAA'), isNull);
  });

  testWidgets('share screen shows id and copy target', (tester) async {
    await tester.pumpWidget(
      const MaterialApp(
        home: InviteShareScreen(localPublicId: 'Sov_m5_fixture'),
      ),
    );
    expect(find.byKey(const Key('invite-share')), findsOneWidget);
    expect(find.text('Sov_m5_fixture'), findsWidgets);
    expect(find.byKey(const Key('invite-copy-id')), findsOneWidget);
    expect(find.textContaining('persistent identifier'), findsOneWidget);
  });

  testWidgets('add contact creates conversation on valid paste', (tester) async {
    final store = MemoryConversationStore();
    final service = ConversationService(
      store: store,
      crypto: FixtureMessageCryptoBridge(),
      transport: FixtureConversationTransport(),
    );
    String? opened;

    await tester.pumpWidget(
      MaterialApp(
        home: AddContactScreen(
          localPublicId: 'Sov_me',
          service: service,
          onConversationReady: (id) => opened = id,
        ),
      ),
    );
    await tester.enterText(find.byKey(const Key('add-contact-field')), 'Sov_peer');
    await tester.tap(find.byKey(const Key('add-contact-confirm')));
    await tester.pumpAndSettle();

    final list = await service.listConversations();
    expect(list, hasLength(1));
    expect(list.single.peerOrGroupId, 'Sov_peer');
    expect(opened, list.single.id);
  });

  testWidgets('add contact rejects invalid id with safe error', (tester) async {
    final service = ConversationService(
      store: MemoryConversationStore(),
      crypto: FixtureMessageCryptoBridge(),
      transport: FixtureConversationTransport(),
    );
    await tester.pumpWidget(
      MaterialApp(
        home: AddContactScreen(
          localPublicId: 'Sov_me',
          service: service,
        ),
      ),
    );
    await tester.enterText(find.byKey(const Key('add-contact-field')), 'phone-number');
    await tester.tap(find.byKey(const Key('add-contact-confirm')));
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('add-contact-error')), findsOneWidget);
    expect(await service.listConversations(), isEmpty);
  });
}
