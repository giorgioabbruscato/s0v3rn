import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/chat/composer.dart';
import 'package:sovereignchat/chat/conversation_list_screen.dart';
import 'package:sovereignchat/chat/conversation_models.dart';
import 'package:sovereignchat/chat/conversation_service.dart';
import 'package:sovereignchat/chat/conversation_store.dart';
import 'package:sovereignchat/chat/message_crypto_bridge.dart';
import 'package:sovereignchat/chat/thread_screen.dart';
import 'package:sovereignchat/home_shell.dart';

void main() {
  late MemoryConversationStore store;
  late FixtureMessageCryptoBridge crypto;
  late ConversationService service;

  setUp(() {
    store = MemoryConversationStore();
    crypto = FixtureMessageCryptoBridge();
    service = ConversationService(
      store: store,
      crypto: crypto,
      transport: FixtureConversationTransport(),
    );
  });

  test('empty list is empty; add 1:1 and group', () async {
    expect(await service.listConversations(), isEmpty);

    await service.ensureConversation(
      ConversationSummary(
        id: 'c-alice',
        title: 'Alice',
        kind: ConversationKind.direct,
        peerOrGroupId: 'Sov_alice',
        unreadCount: 0,
      ),
    );
    await service.ensureConversation(
      ConversationSummary(
        id: 'c-team',
        title: 'Team',
        kind: ConversationKind.group,
        peerOrGroupId: 'grp-team',
        unreadCount: 2,
      ),
    );

    final list = await service.listConversations();
    expect(list.map((c) => c.id), ['c-alice', 'c-team']);
    expect(list[1].unreadCount, 2);
  });

  test('seal send + open history via fixture FFI (no Dart crypto claim)', () async {
    await service.ensureConversation(
      ConversationSummary(
        id: 'c1',
        title: 'Bob',
        kind: ConversationKind.direct,
        peerOrGroupId: 'Sov_bob',
        unreadCount: 0,
      ),
    );

    final sent = await service.sendText(conversationId: 'c1', plaintext: 'hello');
    expect(sent.plaintext, 'hello');
    expect(sent.ciphertext, isNotEmpty);
    // Ciphertext must not equal plaintext UTF-8 (fixture envelope).
    expect(String.fromCharCodes(sent.ciphertext), isNot(equals('hello')));

    final history = await service.loadThread('c1');
    expect(history.single.plaintext, 'hello');
  });

  test('AEAD_FAILED on bad ciphertext yields typed error, no plaintext', () async {
    await service.ensureConversation(
      ConversationSummary(
        id: 'c1',
        title: 'Bob',
        kind: ConversationKind.direct,
        peerOrGroupId: 'Sov_bob',
        unreadCount: 0,
      ),
    );
    await store.appendMessage(
      ChatMessage(
        id: 'bad',
        conversationId: 'c1',
        ciphertext: Uint8List.fromList([0x00, 0x01]),
        plaintext: null,
        sentAt: DateTime.utc(2026, 1, 1),
        direction: MessageDirection.inbound,
        status: MessageDeliveryStatus.delivered,
      ),
    );

    expect(
      () => service.loadThread('c1'),
      throwsA(
        isA<ConversationException>().having(
          (e) => e.code,
          'code',
          ConversationErrorCode.aeadFailed,
        ),
      ),
    );
  });

  test('offline send maps to OFFLINE typed error', () async {
    final offline = ConversationService(
      store: store,
      crypto: crypto,
      transport: FixtureConversationTransport(online: false),
    );
    await offline.ensureConversation(
      ConversationSummary(
        id: 'c1',
        title: 'Bob',
        kind: ConversationKind.direct,
        peerOrGroupId: 'Sov_bob',
        unreadCount: 0,
      ),
    );
    expect(
      () => offline.sendText(conversationId: 'c1', plaintext: 'x'),
      throwsA(
        isA<ConversationException>().having(
          (e) => e.code,
          'code',
          ConversationErrorCode.offline,
        ),
      ),
    );
  });

  test('SESSION_MISSING when crypto bridge reports missing session', () async {
    final missing = ConversationService(
      store: store,
      crypto: FixtureMessageCryptoBridge(sessionMissing: true),
      transport: FixtureConversationTransport(),
    );
    await missing.ensureConversation(
      ConversationSummary(
        id: 'c1',
        title: 'Bob',
        kind: ConversationKind.direct,
        peerOrGroupId: 'Sov_bob',
        unreadCount: 0,
      ),
    );
    expect(
      () => missing.sendText(conversationId: 'c1', plaintext: 'x'),
      throwsA(
        isA<ConversationException>().having(
          (e) => e.code,
          'code',
          ConversationErrorCode.sessionMissing,
        ),
      ),
    );
  });

  testWidgets('list empty state shows invite CTA', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        home: ConversationListScreen(service: service),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('conversation-empty')), findsOneWidget);
    expect(find.byKey(const Key('conversation-invite-cta')), findsOneWidget);
  });

  testWidgets('list shows 1:1 and group; opens thread and sends', (tester) async {
    await service.ensureConversation(
      ConversationSummary(
        id: 'c-alice',
        title: 'Alice',
        kind: ConversationKind.direct,
        peerOrGroupId: 'Sov_alice',
        unreadCount: 1,
      ),
    );
    await service.ensureConversation(
      ConversationSummary(
        id: 'c-team',
        title: 'Team',
        kind: ConversationKind.group,
        peerOrGroupId: 'grp-team',
        unreadCount: 0,
      ),
    );

    await tester.pumpWidget(
      MaterialApp(
        home: ConversationListScreen(service: service),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('conversation-row-c-alice')), findsOneWidget);
    expect(find.byKey(const Key('conversation-row-c-team')), findsOneWidget);
    expect(find.text('1'), findsOneWidget);

    await tester.tap(find.byKey(const Key('conversation-row-c-alice')));
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('thread-screen')), findsOneWidget);
    expect(find.byKey(const Key('composer-field')), findsOneWidget);

    await tester.enterText(find.byKey(const Key('composer-field')), 'hi alice');
    await tester.tap(find.byKey(const Key('composer-send')));
    await tester.pumpAndSettle();
    expect(find.text('hi alice'), findsOneWidget);
  });

  testWidgets('composer widget validates empty send', (tester) async {
    var sent = '';
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: Composer(
            onSend: (t) async => sent = t,
          ),
        ),
      ),
    );
    await tester.tap(find.byKey(const Key('composer-send')));
    await tester.pump();
    expect(sent, isEmpty);

    await tester.enterText(find.byKey(const Key('composer-field')), 'ok');
    await tester.tap(find.byKey(const Key('composer-send')));
    await tester.pump();
    expect(sent, 'ok');
  });

  testWidgets('HomeShell Chat tab shows ConversationListScreen (not smoke)', (
    tester,
  ) async {
    await tester.pumpWidget(
      MaterialApp(
        home: HomeShell(
          identity: const Scaffold(body: Text('id-stub')),
          verification: const Scaffold(body: Text('verify-stub')),
          chat: ConversationListScreen(service: service),
          devices: const Scaffold(body: Text('devices-stub')),
        ),
      ),
    );
    await tester.tap(find.byKey(const Key('nav-chat')));
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('conversation-list')), findsOneWidget);
    expect(find.text('Chat smoke (local node)'), findsNothing);
  });

  testWidgets('thread decrypt fail shows safe error string', (tester) async {
    await service.ensureConversation(
      ConversationSummary(
        id: 'c1',
        title: 'Bob',
        kind: ConversationKind.direct,
        peerOrGroupId: 'Sov_bob',
        unreadCount: 0,
      ),
    );
    await store.appendMessage(
      ChatMessage(
        id: 'bad',
        conversationId: 'c1',
        ciphertext: Uint8List.fromList([0xff]),
        plaintext: null,
        sentAt: DateTime.utc(2026, 1, 1),
        direction: MessageDirection.inbound,
        status: MessageDeliveryStatus.delivered,
      ),
    );

    await tester.pumpWidget(
      MaterialApp(
        home: ThreadScreen(conversationId: 'c1', service: service),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('thread-error')), findsOneWidget);
    expect(find.textContaining('decrypt'), findsOneWidget);
  });
}
