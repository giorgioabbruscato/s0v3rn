import 'dart:convert';
import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/chat/conversation_models.dart';
import 'package:sovereignchat/chat/sealed_blob_backend.dart';
import 'package:sovereignchat/chat/sealed_conversation_store.dart';
import 'package:sovereignchat/safety/mute_block_store.dart';
import 'package:sovereignchat/security/session_data_wiper.dart';

void main() {
  test('durable snapshot never contains plaintext body or preview', () async {
    final backend = MemorySealedBlobBackend();
    final store = SealedConversationStore(backend: backend);
    const secret = 'SECRET_PLAINTEXT_BODY_XYZ';

    await store.upsertConversation(
      const ConversationSummary(
        id: 'c1',
        title: 'Alice',
        kind: ConversationKind.direct,
        peerOrGroupId: 'Sov_alice',
        lastPreview: secret,
      ),
    );
    await store.appendMessage(
      ChatMessage(
        id: 'm1',
        conversationId: 'c1',
        ciphertext: Uint8List.fromList([1, 2, 3, 4]),
        plaintext: secret,
        sentAt: DateTime.utc(2026, 10, 15),
        direction: MessageDirection.outbound,
        status: MessageDeliveryStatus.sent,
      ),
    );
    await store.updateMessage(
      ChatMessage(
        id: 'm1',
        conversationId: 'c1',
        ciphertext: Uint8List.fromList([1, 2, 3, 4]),
        plaintext: secret,
        sentAt: DateTime.utc(2026, 10, 15),
        direction: MessageDirection.outbound,
        status: MessageDeliveryStatus.sent,
      ),
    );

    final snap = backend.utf8Snapshot(SealedConversationStore.defaultStorageKey);
    expect(snap, isNotNull);
    expect(snap!, isNot(contains(secret)));
    expect(snap, isNot(contains('lastPreview')));
    expect(snap, isNot(contains('plaintext')));
    expect(snap, contains('ciphertext_b64'));
  });

  test('clearSessionSecrets strips memory plaintext; durable remains', () async {
    final backend = MemorySealedBlobBackend();
    final store = SealedConversationStore(backend: backend);
    await store.upsertConversation(
      const ConversationSummary(
        id: 'c1',
        title: 'Alice',
        kind: ConversationKind.direct,
        peerOrGroupId: 'Sov_alice',
        lastPreview: 'hi',
      ),
    );
    await store.appendMessage(
      ChatMessage(
        id: 'm1',
        conversationId: 'c1',
        ciphertext: Uint8List.fromList([9]),
        plaintext: 'hi',
        sentAt: DateTime.utc(2026, 10, 15),
        direction: MessageDirection.outbound,
        status: MessageDeliveryStatus.sent,
      ),
    );

    await store.clearSessionSecrets();
    final msgs = await store.messagesFor('c1');
    expect(msgs.single.plaintext, isNull);
    expect((await store.getConversation('c1'))!.lastPreview, isNull);
    expect(
      backend.utf8Snapshot(SealedConversationStore.defaultStorageKey),
      contains('ciphertext_b64'),
    );
  });

  test('wipe removes durable blob (logout)', () async {
    final backend = MemorySealedBlobBackend();
    final store = SealedConversationStore(backend: backend);
    await store.upsertConversation(
      const ConversationSummary(
        id: 'c1',
        title: 'Alice',
        kind: ConversationKind.direct,
        peerOrGroupId: 'Sov_alice',
      ),
    );
    await store.wipe();
    expect(
      await backend.read(SealedConversationStore.defaultStorageKey),
      isNull,
    );
    expect(await store.listConversations(), isEmpty);
  });

  test('reload from durable has ciphertext only', () async {
    final backend = MemorySealedBlobBackend();
    final store = SealedConversationStore(backend: backend);
    await store.appendMessage(
      ChatMessage(
        id: 'm1',
        conversationId: 'c1',
        ciphertext: Uint8List.fromList([7, 8]),
        plaintext: 'visible-only-in-ram',
        sentAt: DateTime.utc(2026, 1, 1),
        direction: MessageDirection.inbound,
        status: MessageDeliveryStatus.delivered,
      ),
    );
    await store.upsertConversation(
      const ConversationSummary(
        id: 'c1',
        title: 'Bob',
        kind: ConversationKind.direct,
        peerOrGroupId: 'Sov_bob',
      ),
    );

    final reloaded = SealedConversationStore(backend: backend);
    final msgs = await reloaded.messagesFor('c1');
    expect(msgs, hasLength(1));
    expect(msgs.single.plaintext, isNull);
    expect(msgs.single.ciphertext, [7, 8]);
  });

  test('sealed mute/block persists ids only; wipe clears', () async {
    final backend = MemorySealedBlobBackend();
    final store = SealedMuteBlockStore(backend: backend);
    await store.ensureLoaded();
    store.mute('c1');
    store.block('Sov_spam');
    store.report(peerId: 'Sov_spam', conversationId: 'c1');
    // allow async flush
    await Future<void>.delayed(const Duration(milliseconds: 20));

    final snap = backend.utf8Snapshot(SealedMuteBlockStore.defaultStorageKey);
    expect(snap, isNotNull);
    expect(snap!, contains('Sov_spam'));
    expect(snap, contains('c1'));
    expect(jsonDecode(snap), isA<Map>());

    final wiper = SessionDataWiper(
      conversations: SealedConversationStore(backend: MemorySealedBlobBackend()),
      safety: store,
    );
    await wiper.onLogout();
    expect(await backend.read(SealedMuteBlockStore.defaultStorageKey), isNull);
    expect(store.isBlocked('Sov_spam'), isFalse);
  });

  test('client local DB policy requires sqlcipher filename', () {
    expect(ClientLocalDbPolicy.current.requireSqlcipher, isTrue);
    expect(ClientLocalDbPolicy.current.filename, 'local.db');
  });
}
