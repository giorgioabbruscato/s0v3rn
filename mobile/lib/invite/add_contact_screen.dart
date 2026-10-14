import 'package:flutter/material.dart';

import '../chat/conversation_models.dart';
import '../chat/conversation_service.dart';
import '../safety/mute_block_store.dart';
import 'invite_id.dart';

/// Paste / scan peer `Sov_` ID and open a 1:1 conversation (FEAT-071).
///
/// Example: `AddContactScreen(localPublicId: me, service: service)`
///
/// Errors: INVALID_ID, LOOKUP_FAILED (safe strings).
///
/// Security: no phone book; soft gap: federation lookup uses fixture success.
class AddContactScreen extends StatefulWidget {
  const AddContactScreen({
    super.key,
    required this.localPublicId,
    required this.service,
    this.onConversationReady,
    this.lookup,
    this.safety,
    this.initialPeerId,
  });

  final String localPublicId;
  final ConversationService service;
  final void Function(String conversationId)? onConversationReady;

  /// Optional federation lookup; null = assume reachable (CI fixture).
  final Future<bool> Function(String peerId)? lookup;

  /// Optional mute/block store (FEAT-075) — blocked peers cannot be added.
  final MuteBlockStore? safety;

  /// Prefill from deep link (TASK-098). Still requires explicit Confirm — never auto-add.
  final String? initialPeerId;

  @override
  State<AddContactScreen> createState() => _AddContactScreenState();
}

class _AddContactScreenState extends State<AddContactScreen> {
  late final TextEditingController _field;
  String? _error;
  bool _busy = false;

  @override
  void initState() {
    super.initState();
    _field = TextEditingController(text: widget.initialPeerId ?? '');
  }

  @override
  void dispose() {
    _field.dispose();
    super.dispose();
  }

  Future<void> _confirm() async {
    setState(() {
      _error = null;
      _busy = true;
    });
    final parsed = InviteId.parse(_field.text);
    if (parsed == null) {
      setState(() {
        _error = 'Invalid SovereignChat ID';
        _busy = false;
      });
      return;
    }
    if (parsed == widget.localPublicId) {
      setState(() {
        _error = 'That is your own ID';
        _busy = false;
      });
      return;
    }
    final safety = widget.safety;
    if (safety != null && !safety.canStartChat(parsed)) {
      setState(() {
        _error = 'This contact is blocked';
        _busy = false;
      });
      return;
    }
    final lookup = widget.lookup;
    if (lookup != null) {
      final ok = await lookup(parsed);
      if (!ok) {
        setState(() {
          _error = 'Unreachable or unknown home server';
          _busy = false;
        });
        return;
      }
    }

    final convId = 'c-$parsed';
    final existing = (await widget.service.listConversations())
        .where((c) => c.peerOrGroupId == parsed)
        .toList();
    if (existing.isEmpty) {
      await widget.service.ensureConversation(
        ConversationSummary(
          id: convId,
          title: parsed,
          kind: ConversationKind.direct,
          peerOrGroupId: parsed,
        ),
      );
    }
    final id = existing.isEmpty ? convId : existing.first.id;
    widget.onConversationReady?.call(id);
    if (mounted) {
      setState(() => _busy = false);
      Navigator.of(context).maybePop(id);
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      key: const Key('add-contact'),
      appBar: AppBar(title: const Text('Add contact')),
      body: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            const Text(
              'Paste a Sov_ ID, invite QR (sovid1:), HTTPS invite link, or '
              'sovereign:// deep link. Confirm is required — links never auto-add. '
              'Camera scan falls back to paste if permission is denied.',
            ),
            const SizedBox(height: 12),
            TextField(
              key: const Key('add-contact-field'),
              controller: _field,
              decoration: const InputDecoration(
                labelText: 'Peer ID or link',
                border: OutlineInputBorder(),
              ),
            ),
            if (_error != null) ...[
              const SizedBox(height: 8),
              Text(
                _error!,
                key: const Key('add-contact-error'),
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
            ],
            const SizedBox(height: 16),
            FilledButton(
              key: const Key('add-contact-confirm'),
              onPressed: _busy ? null : _confirm,
              child: const Text('Start chat'),
            ),
          ],
        ),
      ),
    );
  }
}
