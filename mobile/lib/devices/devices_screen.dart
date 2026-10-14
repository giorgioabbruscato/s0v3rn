import 'dart:math';

import 'package:flutter/material.dart';

import '../security/sensitive_clipboard.dart';

/// Linked-device row for FEAT-059 UI (list / revoke). Pairing QR is out-of-band.
class LinkedDeviceRow {
  LinkedDeviceRow({
    required this.id,
    required this.label,
    this.revoked = false,
  });

  final String id;
  final String label;
  bool revoked;
}

/// Multi-device link / list / revoke surface (FEAT-059).
///
/// Pairing crypto (QR + ECDH) lives in Rust (`sovereign_crypto::device_sync`).
/// This screen manages local linked-device state and shows a QR-ready offer string.
class DevicesScreen extends StatefulWidget {
  const DevicesScreen({super.key});

  @override
  State<DevicesScreen> createState() => _DevicesScreenState();
}

class _DevicesScreenState extends State<DevicesScreen> {
  final _labelCtrl = TextEditingController(text: 'device-b');
  final List<LinkedDeviceRow> _devices = [];
  String? _offerQr;

  @override
  void dispose() {
    _labelCtrl.dispose();
    super.dispose();
  }

  String _newDeviceId() {
    final r = Random.secure();
    final bytes = List<int>.generate(16, (_) => r.nextInt(256));
    return bytes.map((b) => b.toRadixString(16).padLeft(2, '0')).join();
  }

  void _createOffer() {
    final id = _newDeviceId();
    final label = _labelCtrl.text.trim().isEmpty ? 'device' : _labelCtrl.text.trim();
    // Offer wire mirrors Rust prefix; full ECDH completion is in sovereign-crypto.
    final offer =
        'sovdev1:${id}${List.filled(32, 0).map((b) => '00').join()}'
        '${DateTime.now().toUtc().add(const Duration(minutes: 5)).millisecondsSinceEpoch.toRadixString(16)}';
    setState(() {
      _offerQr = offer;
      _devices.add(LinkedDeviceRow(id: id, label: label));
    });
  }

  void _revoke(LinkedDeviceRow d) {
    setState(() => d.revoked = true);
  }

  @override
  Widget build(BuildContext context) {
    final active = _devices.where((d) => !d.revoked).toList();
    return Scaffold(
      appBar: AppBar(title: const Text('Devices')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          const Text(
            'Link a second device with a QR offer (ECDH in Rust). '
            'Conflict rule: higher version wins; equal version → higher device id.',
          ),
          const SizedBox(height: 12),
          TextField(
            key: const Key('device-label'),
            controller: _labelCtrl,
            decoration: const InputDecoration(
              labelText: 'New device label',
              border: OutlineInputBorder(),
            ),
          ),
          const SizedBox(height: 8),
          FilledButton(
            key: const Key('device-link'),
            onPressed: _createOffer,
            child: const Text('Link (create QR offer)'),
          ),
          if (_offerQr != null) ...[
            const SizedBox(height: 12),
            SelectableText(
              _offerQr!,
              key: const Key('device-offer-qr'),
              style: const TextStyle(fontFamily: 'monospace', fontSize: 11),
            ),
            TextButton(
              onPressed: () async {
                await SensitiveClipboard.instance.copy(
                  kind: SensitiveClipboardKind.deviceOffer,
                  text: _offerQr!,
                );
                if (mounted) {
                  ScaffoldMessenger.of(context).showSnackBar(
                    const SnackBar(
                      content: Text(SensitiveClipboard.warningMessage),
                    ),
                  );
                }
              },
              child: const Text('Copy offer'),
            ),
          ],
          const SizedBox(height: 16),
          Text('Linked devices (${active.length} active)',
              style: Theme.of(context).textTheme.titleMedium),
          ..._devices.map((d) {
            return ListTile(
              key: Key('device-row-${d.id}'),
              title: Text(d.label),
              subtitle: Text(d.id, style: const TextStyle(fontSize: 11)),
              trailing: d.revoked
                  ? const Text('revoked')
                  : TextButton(
                      key: Key('device-revoke-${d.id}'),
                      onPressed: () => _revoke(d),
                      child: const Text('Revoke'),
                    ),
            );
          }),
        ],
      ),
    );
  }
}
