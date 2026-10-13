import 'package:flutter/material.dart';

import '../identity/identity_ffi_bridge.dart';
import '../identity/memory_sealed_store.dart';
import '../identity/sealed_identity_store.dart';
import '../identity/secure_sealed_store.dart';
import 'biometric_gate.dart';
import 'device_integrity.dart';
import 'integrity_fail_screen.dart';
import 'unlock_controller.dart';

/// Unlock sheet: integrity → biometric (optional) → PIN + secure-element store.
class UnlockScreen extends StatefulWidget {
  const UnlockScreen({
    super.key,
    required this.onUnlocked,
    this.controller,
    this.store,
    this.publicId,
    this.useSecureStore = true,
  });

  final void Function(String publicId) onUnlocked;
  final UnlockController? controller;
  final SealedIdentityStore? store;

  /// Known public id to restore; defaults to fixture id in test builds.
  final String? publicId;
  final bool useSecureStore;

  @override
  State<UnlockScreen> createState() => _UnlockScreenState();
}

class _UnlockScreenState extends State<UnlockScreen> {
  late final UnlockController _controller;
  late final SealedIdentityStore _store;
  final _pin = TextEditingController();
  IntegrityVerdict? _integrity;
  bool _biometricOk = false;
  bool _offerBiometric = false;
  String _status = 'Checking device integrity…';
  bool _blocked = false;

  @override
  void initState() {
    super.initState();
    _controller = widget.controller ??
        UnlockController(
          integrity: HostIntegrityChecker(),
          biometric: HostBiometricGate(),
          ffi: FixtureIdentityFfi(),
        );
    _store = widget.store ??
        (widget.useSecureStore ? SecureSealedStore() : MemorySealedStore());
    _bootstrap();
  }

  @override
  void dispose() {
    _pin.dispose();
    super.dispose();
  }

  Future<void> _bootstrap() async {
    final verdict = await _controller.gateIntegrity();
    if (!mounted) return;
    if (verdict.isBlocked) {
      setState(() {
        _integrity = verdict;
        _blocked = true;
      });
      return;
    }
    final avail = await _controller.biometricAvailability();
    if (!mounted) return;
    setState(() {
      _integrity = verdict;
      _offerBiometric = avail == BiometricAvailability.available;
      _status = _offerBiometric
          ? 'Authenticate with biometrics or enter PIN'
          : 'Enter PIN (secure-element sealed blob)';
    });
  }

  Future<void> _onBiometric() async {
    final result = await _controller.tryBiometric();
    if (!mounted) return;
    setState(() {
      _biometricOk = result == BiometricResult.success;
      if (result == BiometricResult.success) {
        _status = 'Biometric OK — enter PIN to unseal (Rust)';
      } else if (result == BiometricResult.unavailable) {
        _offerBiometric = false;
        _status = 'Biometrics unavailable — PIN fallback';
      } else {
        _status = 'Biometric failed — use PIN fallback';
      }
    });
  }

  Future<void> _onPinUnlock() async {
    final pin = _pin.text;
    final id = widget.publicId ?? FixtureIdentityFfi.fixturePublicId;
    try {
      final sealed = await _store.load(id);
      final publicId = await _controller.unsealWithPin(sealed, pin);
      if (!mounted) return;
      widget.onUnlocked(publicId);
    } on IdentityStoreException catch (e) {
      if (e.code == 'NOT_FOUND') {
        setState(() => _status = 'No sealed identity yet — continue to create');
        return;
      }
      setState(() => _status = e.message);
    } on Object {
      setState(() => _status = 'Unlock failed');
    }
  }

  void _continueFirstRun() {
    widget.onUnlocked(widget.publicId ?? 'pending-create');
  }

  @override
  Widget build(BuildContext context) {
    if (_blocked && _integrity != null) {
      return IntegrityFailScreen(
        verdict: _integrity!,
        onRetry: () {
          setState(() {
            _blocked = false;
            _status = 'Checking device integrity…';
          });
          _bootstrap();
        },
      );
    }

    return Scaffold(
      key: const Key('unlock-screen'),
      appBar: AppBar(title: const Text('Unlock')),
      body: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(
              'Phase 5 key hierarchy: OS secure element holds the sealed '
              'blob; PIN unlocks Rust AEAD. Biometrics gate the session only.',
              style: Theme.of(context).textTheme.bodyMedium,
            ),
            const SizedBox(height: 16),
            if (_offerBiometric)
              FilledButton.icon(
                key: const Key('unlock-biometric'),
                onPressed: _onBiometric,
                icon: const Icon(Icons.fingerprint),
                label: Text(_biometricOk ? 'Biometric verified' : 'Use biometrics'),
              ),
            const SizedBox(height: 12),
            TextField(
              key: const Key('unlock-pin'),
              controller: _pin,
              obscureText: true,
              decoration: const InputDecoration(
                labelText: 'PIN',
                helperText: 'Fallback / required for unseal — never logged',
                border: OutlineInputBorder(),
              ),
            ),
            const SizedBox(height: 12),
            FilledButton(
              key: const Key('unlock-pin-submit'),
              onPressed: _onPinUnlock,
              child: const Text('Unlock with PIN'),
            ),
            const SizedBox(height: 8),
            TextButton(
              key: const Key('unlock-first-run'),
              onPressed: _continueFirstRun,
              child: const Text('First run — continue without unlock'),
            ),
            const SizedBox(height: 16),
            Text(_status, key: const Key('unlock-status')),
          ],
        ),
      ),
    );
  }
}
