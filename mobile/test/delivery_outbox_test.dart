import 'dart:convert';
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/chat/conversation_models.dart';
import 'package:sovereignchat/chat/conversation_service.dart';
import 'package:sovereignchat/chat/conversation_store.dart';
import 'package:sovereignchat/chat/message_crypto_bridge.dart';
import 'package:sovereignchat/chat/outbox.dart';
import 'package:sovereignchat/chat/thread_screen.dart';

void main() {
  test('outbox queues offline send and retries to sent', () async {
    final store = MemoryConversationStore();
    final crypto = FixtureMessageCryptoBridge();
    final transport = FixtureConversationTransport(online: false);
    final outbox = OutboxQueue();
    final service = ConversationService(
      store: store,
      crypto: crypto,
      transport: transport,
      outbox: outbox,
    );
    await service.ensureConversation(
      const ConversationSummary(
        id: 'c1',
        title: 'Bob',
        kind: ConversationKind.direct,
        peerOrGroupId: 'Sov_bob',
      ),
    );

    final queued = await service.sendText(
      conversationId: 'c1',
      plaintext: 'queued',
      queueIfOffline: true,
    );
    expect(queued.status, MessageDeliveryStatus.pending);
    expect(outbox.pending, hasLength(1));

    transport.online = true;
    final flushed = await service.flushOutbox();
    expect(flushed, 1);
    expect(outbox.pending, isEmpty);
  });

  test('outbox flush marks sent when online', () async {
    final store = MemoryConversationStore();
    final transport = FixtureConversationTransport(online: true);
    final outbox = OutboxQueue();
    final service = ConversationService(
      store: store,
      crypto: FixtureMessageCryptoBridge(),
      transport: transport,
      outbox: outbox,
    );
    await service.ensureConversation(
      const ConversationSummary(
        id: 'c1',
        title: 'Bob',
        kind: ConversationKind.direct,
        peerOrGroupId: 'Sov_bob',
      ),
    );
    final sealed = await FixtureMessageCryptoBridge().seal(
      'c1',
      Uint8List.fromList(utf8.encode('later')),
    );
    outbox.enqueue(
      ChatMessage(
        id: 'm-q',
        conversationId: 'c1',
        ciphertext: sealed,
        plaintext: 'later',
        sentAt: DateTime.utc(2026, 1, 1),
        direction: MessageDirection.outbound,
        status: MessageDeliveryStatus.pending,
      ),
    );

    final flushed = await service.flushOutbox();
    expect(flushed, 1);
    expect(outbox.pending, isEmpty);
  });

  test('deliveryLabel covers pending/sent/delivered/failed', () {
    expect(deliveryLabel(MessageDeliveryStatus.pending), 'Pending');
    expect(deliveryLabel(MessageDeliveryStatus.sent), 'Sent');
    expect(deliveryLabel(MessageDeliveryStatus.delivered), 'Delivered');
    expect(deliveryLabel(MessageDeliveryStatus.failed), 'Failed');
  });

  testWidgets('thread shows delivery tick on outbound bubble', (tester) async {
    final store = MemoryConversationStore();
    final service = ConversationService(
      store: store,
      crypto: FixtureMessageCryptoBridge(),
      transport: FixtureConversationTransport(),
    );
    await service.ensureConversation(
      const ConversationSummary(
        id: 'c1',
        title: 'Bob',
        kind: ConversationKind.direct,
        peerOrGroupId: 'Sov_bob',
      ),
    );
    await service.sendText(conversationId: 'c1', plaintext: 'hi');

    await tester.pumpWidget(
      MaterialApp(
        home: ThreadScreen(conversationId: 'c1', service: service),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('delivery-tick')), findsWidgets);
  });
}
