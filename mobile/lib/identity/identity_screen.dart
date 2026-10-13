import 'package:flutter/material.dart';

import 'identity_ffi_bridge.dart';
import 'memory_sealed_store.dart';
import 'sealed_identity_store.dart';
import 'secure_sealed_store.dart';

/// Identity unlock / persist screen (FEAT-051).
///
/// Production uses [SecureSealedStore] (Keychain/Keystore). Tests inject
/// [MemorySealedStore] + [FixtureIdentityFfi].
class IdentityScreen extends StatefulWidget {
  const IdentityScreen({
    super.key,
    this.ffi,
    this.store,
    this.useSecureStore = true,
  });

  final IdentityFfiBridge? ffi;
  final SealedIdentityStore? store;

  /// When true and [store] is null, use Keychain/Keystore-backed store.
  final bool useSecureStore;

  @override
  State<IdentityScreen> createState() => _IdentityScreenState();
}

class _IdentityScreenState extends State<IdentityScreen> {
  late final IdentitySession _session;
  final _pin = TextEditingController();
  String _status = 'No identity';
  String? _publicId;

  @override
  void initState() {
    super.initState();
    final store = widget.store ??
        (widget.useSecureStore ? SecureSealedStore() : MemorySealedStore());
    _session = IdentitySession(
      ffi: widget.ffi ?? FixtureIdentityFfi(),
      store: store,
    );
  }

  @override
  void dispose() {
    _pin.dispose();
    super.dispose();
  }

  Future<void> _create() async {
    try {
      final id = await _session.createAndPersist(_pin.text);
      setState(() {
        _publicId = id;
        _status = 'Saved (sealed) — restart-safe';
      });
    } on IdentityStoreException catch (e) {
      setState(() => _status = e.message);
    }
  }

  Future<void> _restore() async {
    final id = _publicId ?? FixtureIdentityFfi.fixturePublicId;
    try {
      final restored = await _session.restore(_pin.text, id);
      setState(() {
        _publicId = restored;
        _status = 'Restored from Keystore/Keychain';
      });
    } on IdentityStoreException catch (e) {
      setState(() => _status = e.message);
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Identity')),
      body: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            TextField(
              key: const Key('identity-pin'),
              controller: _pin,
              obscureText: true,
              decoration: const InputDecoration(
                labelText: 'PIN',
                helperText: 'Never logged; unlocks Rust seal/unseal',
              ),
            ),
            const SizedBox(height: 12),
            FilledButton(
              key: const Key('identity-create'),
              onPressed: _create,
              child: const Text('Create & persist sealed identity'),
            ),
            const SizedBox(height: 8),
            OutlinedButton(
              key: const Key('identity-restore'),
              onPressed: _restore,
              child: const Text('Restore after restart'),
            ),
            const SizedBox(height: 24),
            Text(
              _publicId == null ? 'public_id: —' : 'public_id: $_publicId',
              key: const Key('identity-public-id'),
            ),
            Text(_status, key: const Key('identity-status')),
          ],
        ),
      ),
    );
  }
}
