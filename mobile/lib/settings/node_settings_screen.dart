import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';

import '../network/spki_pinning.dart';
import 'node_config.dart';

/// Point the app at a self-hosted node (FEAT-077 / TASK-090).
///
/// Docs: `docs/self-host-quickstart.md` (FEAT-065); pin rotation:
/// `_config/tls-pin-rotation.md`.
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
  late final TextEditingController _pinPrimary;
  late final TextEditingController _pinBackup;
  bool _ackHttp = false;
  String? _error;
  String? _status;
  bool _busy = false;

  @override
  void initState() {
    super.initState();
    final cur = widget.store.current;
    _url = TextEditingController(text: cur?.baseUrl ?? widget.initialUrl);
    _pinPrimary = TextEditingController(text: cur?.tlsPins?.primary ?? '');
    _pinBackup = TextEditingController(text: cur?.tlsPins?.backup ?? '');
  }

  @override
  void dispose() {
    _url.dispose();
    _pinPrimary.dispose();
    _pinBackup.dispose();
    super.dispose();
  }

  SpkiPinSet? _pinsOrNull() {
    final p = _pinPrimary.text.trim();
    final b = _pinBackup.text.trim();
    if (p.isEmpty && b.isEmpty) return null;
    if (p.isEmpty || b.isEmpty || p == b) {
      throw const FormatException('HTTPS needs distinct primary and backup SPKI pins');
    }
    return SpkiPinSet(primary: p, backup: b);
  }

  Future<void> _save() async {
    setState(() {
      _busy = true;
      _error = null;
      _status = null;
    });
    SpkiPinSet? pins;
    try {
      pins = _pinsOrNull();
    } on FormatException catch (e) {
      setState(() {
        _error = e.message;
        _busy = false;
      });
      return;
    } on ArgumentError catch (e) {
      setState(() {
        _error = e.message?.toString() ?? 'Invalid SPKI pins';
        _busy = false;
      });
      return;
    }

    final cfg = NodeConfig.parse(
      _url.text,
      acknowledgeInsecureHttp: _ackHttp,
      tlsPins: pins,
    );
    if (cfg == null) {
      setState(() {
        final raw = _url.text.trim();
        if (raw.startsWith('http://')) {
          _error = kReleaseMode
              ? 'Release builds require https:// (cleartext disabled)'
              : 'Cleartext HTTP only for localhost / 10.0.2.2 in debug';
        } else {
          _error = 'Invalid node URL';
        }
        _busy = false;
      });
      return;
    }
    if (cfg.baseUrl.startsWith('https://') && cfg.tlsPins == null) {
      setState(() {
        _error = 'HTTPS requires primary + backup SPKI pins (TASK-090)';
        _busy = false;
      });
      return;
    }
    final health = await (widget.healthClient ?? FixtureNodeHealthClient())
        .check(cfg.baseUrl, tlsPins: cfg.tlsPins);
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
          const SizedBox(height: 12),
          TextField(
            key: const Key('node-pin-primary'),
            controller: _pinPrimary,
            decoration: const InputDecoration(
              labelText: 'TLS SPKI pin (primary)',
              border: OutlineInputBorder(),
              helperText: 'Base64 SHA-256 of SubjectPublicKeyInfo',
            ),
          ),
          const SizedBox(height: 8),
          TextField(
            key: const Key('node-pin-backup'),
            controller: _pinBackup,
            decoration: const InputDecoration(
              labelText: 'TLS SPKI pin (backup)',
              border: OutlineInputBorder(),
              helperText: 'Rotation standby — must differ from primary',
            ),
          ),
          if (!kReleaseMode)
            CheckboxListTile(
              key: const Key('node-ack-http'),
              value: _ackHttp,
              onChanged: (v) => setState(() => _ackHttp = v ?? false),
              title: const Text(
                'Debug lab: I will only use cleartext on localhost / emulator',
              ),
              subtitle: const Text(
                'Remote http:// is always rejected; release requires https://',
              ),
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
