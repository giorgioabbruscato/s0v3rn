import 'package:flutter/material.dart';

import 'node_config.dart';

/// Point the app at a self-hosted node (FEAT-077).
///
/// Docs: `docs/self-host-quickstart.md` (FEAT-065).
class NodeSettingsScreen extends StatefulWidget {
  const NodeSettingsScreen({
    super.key,
    required this.store,
    this.healthClient,
    this.initialUrl = 'http://127.0.0.1:8443',
  });

  final NodeConfigStore store;
  final NodeHealthClient? healthClient;
  final String initialUrl;

  @override
  State<NodeSettingsScreen> createState() => _NodeSettingsScreenState();
}

class _NodeSettingsScreenState extends State<NodeSettingsScreen> {
  late final TextEditingController _url;
  bool _ackHttp = false;
  String? _error;
  String? _status;
  bool _busy = false;

  @override
  void initState() {
    super.initState();
    _url = TextEditingController(
      text: widget.store.current?.baseUrl ?? widget.initialUrl,
    );
  }

  @override
  void dispose() {
    _url.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    setState(() {
      _busy = true;
      _error = null;
      _status = null;
    });
    final cfg = NodeConfig.parse(
      _url.text,
      acknowledgeInsecureHttp: _ackHttp,
    );
    if (cfg == null) {
      setState(() {
        _error = _url.text.trim().startsWith('http://')
            ? 'Insecure HTTP — confirm for local/dev only'
            : 'Invalid node URL';
        _busy = false;
      });
      return;
    }
    final health = await (widget.healthClient ?? FixtureNodeHealthClient())
        .check(cfg.baseUrl);
    if (!health.ok) {
      setState(() {
        _error = health.message ?? 'Health check failed';
        _busy = false;
      });
      return;
    }
    widget.store.save(cfg);
    setState(() {
      _status = 'Saved — ${health.message}';
      _busy = false;
    });
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      key: const Key('node-settings'),
      appBar: AppBar(title: const Text('Node')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          const Text(
            'Point this client at your self-hosted sovereign-node. '
            'Operators process opaque ciphertext only — there is no admin '
            'message viewer.',
          ),
          const SizedBox(height: 12),
          TextField(
            key: const Key('node-url-field'),
            controller: _url,
            decoration: const InputDecoration(
              labelText: 'Node base URL',
              border: OutlineInputBorder(),
              helperText: 'Prefer https:// — http only for local/dev',
            ),
          ),
          CheckboxListTile(
            key: const Key('node-ack-http'),
            value: _ackHttp,
            onChanged: (v) => setState(() => _ackHttp = v ?? false),
            title: const Text('I understand cleartext HTTP is for local/dev only'),
            controlAffinity: ListTileControlAffinity.leading,
          ),
          if (_error != null)
            Text(
              _error!,
              key: const Key('node-settings-error'),
              style: TextStyle(color: Theme.of(context).colorScheme.error),
            ),
          if (_status != null)
            Text(_status!, key: const Key('node-settings-status')),
          const SizedBox(height: 12),
          FilledButton(
            key: const Key('node-save'),
            onPressed: _busy ? null : _save,
            child: const Text('Validate & save'),
          ),
          TextButton(
            key: const Key('node-docs-link'),
            onPressed: () {},
            child: const Text('Open self-host quickstart docs'),
          ),
        ],
      ),
    );
  }
}
