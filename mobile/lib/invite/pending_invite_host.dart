import 'package:flutter/material.dart';

import '../chat/conversation_service.dart';
import '../chat/conversation_store.dart';
import '../chat/message_crypto_bridge.dart';
import 'add_contact_screen.dart';
import 'deep_link_router.dart';

/// After unlock, surface pending invite as confirm UI only — never silent add
/// (TASK-098 / FEAT-071).
///
/// Example:
/// ```dart
/// PendingInviteHost(localPublicId: id, child: HomeShell(...))
/// ```
///
/// Security: peer id from [DeepLinkRouter] only; user must tap Start chat.
class PendingInviteHost extends StatefulWidget {
  const PendingInviteHost({
    super.key,
    required this.localPublicId,
    required this.child,
    this.conversationService,
  });

  final String localPublicId;
  final Widget child;
  final ConversationService? conversationService;

  @override
  State<PendingInviteHost> createState() => _PendingInviteHostState();
}

class _PendingInviteHostState extends State<PendingInviteHost> {
  bool _presented = false;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) => _maybePresent());
  }

  @override
  void didUpdateWidget(covariant PendingInviteHost oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.localPublicId != widget.localPublicId) {
      _presented = false;
      WidgetsBinding.instance.addPostFrameCallback((_) => _maybePresent());
    }
  }

  Future<void> _maybePresent() async {
    if (!mounted || _presented) return;
    final peer = DeepLinkRouter.peek();
    if (peer == null) return;
    _presented = true;

    final proceed = await showDialog<bool>(
      context: context,
      barrierDismissible: false,
      builder: (ctx) => AlertDialog(
        key: const Key('pending-invite-confirm'),
        title: const Text('Add contact?'),
        content: Text(
          'An invite link opened for:\n\n$peer\n\n'
          'This does not add the contact until you confirm.',
        ),
        actions: [
          TextButton(
            key: const Key('pending-invite-dismiss'),
            onPressed: () {
              DeepLinkRouter.clear();
              Navigator.of(ctx).pop(false);
            },
            child: const Text('Dismiss'),
          ),
          FilledButton(
            key: const Key('pending-invite-continue'),
            onPressed: () => Navigator.of(ctx).pop(true),
            child: const Text('Continue'),
          ),
        ],
      ),
    );

    if (!mounted || proceed != true) return;

    final peerId = DeepLinkRouter.consume();
    if (peerId == null) return;

    final service = widget.conversationService ??
        ConversationService(
          store: MemoryConversationStore(),
          crypto: MessageCryptoBridge.forApp(),
          transport: FixtureConversationTransport(),
        );

    await Navigator.of(context).push<void>(
      MaterialPageRoute(
        builder: (_) => AddContactScreen(
          localPublicId: widget.localPublicId,
          service: service,
          initialPeerId: peerId,
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) => widget.child;
}
