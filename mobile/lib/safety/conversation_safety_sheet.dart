import 'package:flutter/material.dart';

import 'mute_block_store.dart';

/// Mute / block / report actions for a conversation (FEAT-075).
class ConversationSafetySheet extends StatelessWidget {
  const ConversationSafetySheet({
    super.key,
    required this.store,
    required this.conversationId,
    required this.peerId,
  });

  final MuteBlockStore store;
  final String conversationId;
  final String peerId;

  @override
  Widget build(BuildContext context) {
    final muted = store.isMuted(conversationId);
    final blocked = store.isBlocked(peerId);
    return SafeArea(
      child: Column(
        key: const Key('safety-sheet'),
        mainAxisSize: MainAxisSize.min,
        children: [
          ListTile(
            key: const Key('safety-mute'),
            leading: Icon(muted ? Icons.notifications_active : Icons.notifications_off),
            title: Text(muted ? 'Unmute' : 'Mute'),
            onTap: () {
              if (muted) {
                store.unmute(conversationId);
              } else {
                store.mute(conversationId);
              }
              Navigator.pop(context, 'mute');
            },
          ),
          ListTile(
            key: const Key('safety-block'),
            leading: const Icon(Icons.block),
            title: Text(blocked ? 'Unblock' : 'Block'),
            onTap: () {
              if (blocked) {
                store.unblock(peerId);
              } else {
                store.block(peerId);
              }
              Navigator.pop(context, 'block');
            },
          ),
          ListTile(
            key: const Key('safety-report'),
            leading: const Icon(Icons.flag_outlined),
            title: const Text('Report'),
            onTap: () {
              store.report(peerId: peerId, conversationId: conversationId);
              Navigator.pop(context, 'report');
            },
          ),
        ],
      ),
    );
  }
}
