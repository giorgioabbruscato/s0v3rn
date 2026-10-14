import 'package:flutter/material.dart';

import '../invite/add_contact_screen.dart';
import '../invite/invite_share_screen.dart';
import 'conversation_models.dart';
import 'conversation_service.dart';
import 'thread_screen.dart';

/// Conversation list replacing chat smoke (FEAT-070).
///
/// Example: `ConversationListScreen(service: service)`
///
/// Empty state exposes invite CTA (FEAT-071). Unread badges are local only
/// (no read receipts).
///
/// Security: previews are local-decrypted only; never logged.
class ConversationListScreen extends StatefulWidget {
  const ConversationListScreen({
    super.key,
    required this.service,
    this.onInvite,
    this.localPublicId = 'Sov_m5_fixture',
  });

  final ConversationService service;

  /// Optional invite navigation (FEAT-071).
  final VoidCallback? onInvite;

  /// Local identity for share / add-contact (FEAT-071).
  final String localPublicId;

  @override
  State<ConversationListScreen> createState() => _ConversationListScreenState();
}

class _ConversationListScreenState extends State<ConversationListScreen> {
  List<ConversationSummary> _items = [];
  bool _loading = true;

  @override
  void initState() {
    super.initState();
    _reload();
  }

  Future<void> _reload() async {
    final list = await widget.service.listConversations();
    if (!mounted) return;
    setState(() {
      _items = list;
      _loading = false;
    });
  }

  void _openThread(ConversationSummary c) {
    Navigator.of(context)
        .push(
      MaterialPageRoute<void>(
        builder: (_) => ThreadScreen(
          conversationId: c.id,
          service: widget.service,
          title: c.title,
        ),
      ),
    )
        .then((_) => _reload());
  }

  void _openInvite() {
    if (widget.onInvite != null) {
      widget.onInvite!();
      return;
    }
    Navigator.of(context).push(
      MaterialPageRoute<void>(
        builder: (_) => InviteShareScreen(localPublicId: widget.localPublicId),
      ),
    );
  }

  Future<void> _openAddContact() async {
    final id = await Navigator.of(context).push<String>(
      MaterialPageRoute(
        builder: (_) => AddContactScreen(
          localPublicId: widget.localPublicId,
          service: widget.service,
        ),
      ),
    );
    await _reload();
    if (id != null && mounted) {
      final list = await widget.service.listConversations();
      final match = list.where((c) => c.id == id);
      if (match.isNotEmpty) _openThread(match.first);
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      key: const Key('conversation-list'),
      appBar: AppBar(
        title: const Text('Conversations'),
        actions: [
          IconButton(
            key: const Key('conversation-invite-action'),
            icon: const Icon(Icons.qr_code_2_outlined),
            tooltip: 'Share invite',
            onPressed: _openInvite,
          ),
          IconButton(
            key: const Key('conversation-add-action'),
            icon: const Icon(Icons.person_add_outlined),
            tooltip: 'Add contact',
            onPressed: _openAddContact,
          ),
        ],
      ),
      body: _loading
          ? const Center(child: CircularProgressIndicator())
          : _items.isEmpty
              ? _EmptyState(onInvite: _openAddContact)
              : ListView.separated(
                  itemCount: _items.length,
                  separatorBuilder: (_, __) => const Divider(height: 1),
                  itemBuilder: (context, i) {
                    final c = _items[i];
                    return ListTile(
                      key: Key('conversation-row-${c.id}'),
                      leading: Icon(
                        c.kind == ConversationKind.group
                            ? Icons.groups_outlined
                            : Icons.person_outline,
                      ),
                      title: Text(c.title),
                      subtitle: Text(
                        c.lastPreview ??
                            (c.kind == ConversationKind.group
                                ? 'Group'
                                : c.peerOrGroupId),
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                      ),
                      trailing: c.unreadCount > 0
                          ? CircleAvatar(
                              radius: 12,
                              child: Text(
                                '${c.unreadCount}',
                                style: const TextStyle(fontSize: 12),
                              ),
                            )
                          : null,
                      onTap: () => _openThread(c),
                    );
                  },
                ),
    );
  }
}

class _EmptyState extends StatelessWidget {
  const _EmptyState({required this.onInvite});

  final VoidCallback onInvite;

  @override
  Widget build(BuildContext context) {
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(24),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          key: const Key('conversation-empty'),
          children: [
            const Text(
              'No conversations yet',
              style: TextStyle(fontSize: 18, fontWeight: FontWeight.w600),
            ),
            const SizedBox(height: 8),
            const Text(
              'Invite someone with their Sov_ ID or QR to start a chat.',
              textAlign: TextAlign.center,
            ),
            const SizedBox(height: 16),
            FilledButton.icon(
              key: const Key('conversation-invite-cta'),
              onPressed: onInvite,
              icon: const Icon(Icons.person_add_outlined),
              label: const Text('Invite contact'),
            ),
          ],
        ),
      ),
    );
  }
}
