import 'package:flutter/material.dart';

/// Text composer for a conversation thread (FEAT-070).
///
/// Example: `Composer(onSend: (t) async => service.sendText(...))`
///
/// Errors: empty text is ignored; send failures are handled by the parent.
///
/// Security: does not log message body.
class Composer extends StatefulWidget {
  const Composer({
    super.key,
    required this.onSend,
    this.enabled = true,
  });

  final Future<void> Function(String text) onSend;
  final bool enabled;

  @override
  State<Composer> createState() => _ComposerState();
}

class _ComposerState extends State<Composer> {
  final _controller = TextEditingController();
  bool _busy = false;

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  Future<void> _submit() async {
    final text = _controller.text.trim();
    if (text.isEmpty || _busy || !widget.enabled) return;
    setState(() => _busy = true);
    try {
      await widget.onSend(text);
      _controller.clear();
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.fromLTRB(8, 4, 8, 8),
      child: Row(
        children: [
          Expanded(
            child: TextField(
              key: const Key('composer-field'),
              controller: _controller,
              enabled: widget.enabled && !_busy,
              decoration: const InputDecoration(
                hintText: 'Message',
                border: OutlineInputBorder(),
                isDense: true,
              ),
              onSubmitted: (_) => _submit(),
            ),
          ),
          const SizedBox(width: 8),
          IconButton(
            key: const Key('composer-send'),
            onPressed: widget.enabled && !_busy ? _submit : null,
            icon: const Icon(Icons.send),
            tooltip: 'Send',
          ),
        ],
      ),
    );
  }
}
