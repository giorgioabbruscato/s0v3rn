import 'package:flutter/material.dart';

import 'composer.dart';
import 'conversation_models.dart';
import 'conversation_service.dart';
import 'outbox.dart';

/// Thread history + composer for one conversation (FEAT-070).
///
/// Example: `ThreadScreen(conversationId: 'c1', service: service)`
///
/// Errors: shows safe strings for offline / session / AEAD / send rejected.
///
/// Security: never logs plaintext; failed open shows typed error only.
class ThreadScreen extends StatefulWidget {
  const ThreadScreen({
    super.key,
    required this.conversationId,
    required this.service,
    this.title,
  });

  final String conversationId;
  final ConversationService service;
  final String? title;

  @override
  State<ThreadScreen> createState() => _ThreadScreenState();
}

class _ThreadScreenState extends State<ThreadScreen> {
  List<ChatMessage> _messages = [];
  String? _error;
  bool _loading = true;

  @override
  void initState() {
    super.initState();
    _reload();
  }

  Future<void> _reload() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final msgs = await widget.service.loadThread(widget.conversationId);
      if (!mounted) return;
      setState(() {
        _messages = msgs;
        _loading = false;
      });
    } on ConversationException catch (e) {
      if (!mounted) return;
      setState(() {
        _error = _safeMessage(e);
        _loading = false;
      });
    } on Object {
      if (!mounted) return;
      setState(() {
        _error = 'Could not load thread';
        _loading = false;
      });
    }
  }

  String _safeMessage(ConversationException e) {
    switch (e.code) {
      case ConversationErrorCode.offline:
        return 'Offline — check your node connection';
      case ConversationErrorCode.sessionMissing:
        return 'Session missing — resync required';
      case ConversationErrorCode.aeadFailed:
        return 'Could not decrypt message';
      case ConversationErrorCode.nativeMissing:
        return 'Native crypto unavailable';
      case ConversationErrorCode.sendRejected:
        return 'Send rejected — try again later';
    }
  }

  Future<void> _send(String text) async {
    try {
      await widget.service.sendText(
        conversationId: widget.conversationId,
        plaintext: text,
      );
      await _reload();
    } on ConversationException catch (e) {
      if (!mounted) return;
      setState(() => _error = _safeMessage(e));
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      key: const Key('thread-screen'),
      appBar: AppBar(title: Text(widget.title ?? 'Chat')),
      body: Column(
        children: [
          if (_error != null)
            Container(
              key: const Key('thread-error'),
              width: double.infinity,
              color: Theme.of(context).colorScheme.errorContainer,
              padding: const EdgeInsets.all(12),
              child: Row(
                children: [
                  Expanded(child: Text(_error!)),
                  TextButton(
                    onPressed: () {
                      setState(() => _error = null);
                      _reload();
                    },
                    child: const Text('Retry'),
                  ),
                ],
              ),
            ),
          Expanded(
            child: _loading
                ? const Center(child: CircularProgressIndicator())
                : ListView.builder(
                    padding: const EdgeInsets.all(12),
                    itemCount: _messages.length,
                    itemBuilder: (context, i) {
                      final m = _messages[i];
                      final mine = m.direction == MessageDirection.outbound;
                      return Align(
                        alignment:
                            mine ? Alignment.centerRight : Alignment.centerLeft,
                        child: Container(
                          key: Key('bubble-${m.id}'),
                          margin: const EdgeInsets.symmetric(vertical: 4),
                          padding: const EdgeInsets.symmetric(
                            horizontal: 12,
                            vertical: 8,
                          ),
                          decoration: BoxDecoration(
                            color: mine
                                ? Theme.of(context).colorScheme.primaryContainer
                                : Theme.of(context)
                                    .colorScheme
                                    .surfaceContainerHighest,
                            borderRadius: BorderRadius.circular(12),
                          ),
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.end,
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              Text(m.plaintext ?? '…'),
                              if (mine)
                                Text(
                                  deliveryLabel(m.status),
                                  key: const Key('delivery-tick'),
                                  style: Theme.of(context).textTheme.labelSmall,
                                ),
                            ],
                          ),
                        ),
                      );
                    },
                  ),
          ),
          Composer(onSend: _send, enabled: _error == null || _messages.isNotEmpty),
        ],
      ),
    );
  }
}
