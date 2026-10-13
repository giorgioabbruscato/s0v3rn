import 'dart:typed_data';

import 'package:flutter/material.dart';

import 'chat_smoke_client.dart';

/// Local-node 1:1 chat smoke UI (FEAT-051). Ciphertext only — no plaintext logs.
class ChatSmokeScreen extends StatefulWidget {
  const ChatSmokeScreen({
    super.key,
    this.initialBaseUrl = 'http://127.0.0.1:8443',
    this.client,
  });

  final String initialBaseUrl;
  final ChatSmokeClient? client;

  @override
  State<ChatSmokeScreen> createState() => _ChatSmokeScreenState();
}

class _ChatSmokeScreenState extends State<ChatSmokeScreen> {
  late final TextEditingController _url;
  String _status = 'Idle';
  bool _busy = false;

  @override
  void initState() {
    super.initState();
    _url = TextEditingController(text: widget.initialBaseUrl);
  }

  @override
  void dispose() {
    _url.dispose();
    super.dispose();
  }

  ChatSmokeClient _client() =>
      widget.client ?? ChatSmokeClient(baseUrl: _url.text.trim());

  Future<void> _runSmoke() async {
    setState(() {
      _busy = true;
      _status = 'Running…';
    });
    try {
      final c = _client();
      if (!await c.health()) {
        setState(() => _status = 'Node unreachable (start local sovereign-node)');
        return;
      }
      const swarm = 'm5-smoke-swarm';
      final cipher = Uint8List.fromList([0xee, 0x2e, 0x01, 0x02, 0x03, 0x04]);
      final mid = 'm5-${DateTime.now().millisecondsSinceEpoch}';
      await c.sendCiphertext(
        messageId: mid,
        swarmId: swarm,
        ciphertext: cipher,
      );
      final got = await c.fetchCiphertexts(swarm);
      final ok = got.any(
        (b) =>
            b.length == cipher.length &&
            List.generate(b.length, (i) => b[i] == cipher[i]).every((e) => e),
      );
      setState(() => _status = ok ? 'PASS: send+receive ciphertext' : 'FAIL: mismatch');
    } on ChatSmokeException catch (e) {
      setState(() => _status = 'FAIL: ${e.message}');
    } on Object {
      setState(() => _status = 'FAIL: network error');
    } finally {
      setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Chat smoke (local node)')),
      body: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            TextField(
              key: const Key('chat-node-url'),
              controller: _url,
              decoration: const InputDecoration(
                labelText: 'sovereign-node base URL',
                helperText: 'Local only — never point at production cloud',
              ),
            ),
            const SizedBox(height: 16),
            FilledButton(
              key: const Key('chat-smoke-run'),
              onPressed: _busy ? null : _runSmoke,
              child: const Text('Run 1:1 ciphertext smoke'),
            ),
            const SizedBox(height: 24),
            Text(_status, key: const Key('chat-smoke-status')),
          ],
        ),
      ),
    );
  }
}
