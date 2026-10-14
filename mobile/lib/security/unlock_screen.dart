import 'package:flutter/material.dart';

import '../identity/identity_ffi_bridge.dart';
import '../identity/memory_sealed_store.dart';
import '../identity/sealed_identity_store.dart';
import '../identity/secure_sealed_store.dart';
import 'biometric_gate.dart';
import 'device_integrity.dart';
import 'integrity_fail_screen.dart';
import 'integrity_unknown_screen.dart';
import 'pin_lockout.dart';
import 'secure_pin_attempt_store.dart';
import 'unlock_controller.dart';

/// Unlock sheet: integrity → biometric (optional) → PIN + secure-element store.
///
/// Shows progressive lockout status (TASK-088) without echoing PIN material.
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
  bool _needsIntegrityAck = false;
  bool _integrityAcked = false;
  bool _pinSubmitting = false;
  Duration _lockoutRemaining = Duration.zero;

  @override
  void initState() {
    super.initState();
    _controller = widget.controller ??
        UnlockController(
          integrity: HostIntegrityChecker(),
          biometric: HostBiometricGate(),
          ffi: FixtureIdentityFfi(),
          attemptStore: SecurePinAttemptStore(),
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

  Future<void> _refreshLockout() async {
    final remaining = await _controller.remainingLockout();
    if (!mounted) return;
    setState(() {
      _lockoutRemaining = remaining;
      if (remaining > Duration.zero) {
        _status = PinLockoutException(remaining).message;
      }
    });
  }

  Future<void> _bootstrap() async {
    final verdict = await _controller.gateIntegrity();
    if (!mounted) return;
    if (verdict.isBlocked) {
      setState(() {
        _integrity = verdict;
        _blocked = true;
        _needsIntegrityAck = false;
      });
      return;
    }
    if (verdict.requiresAcknowledgment && !_integrityAcked) {
      setState(() {
        _integrity = verdict;
        _needsIntegrityAck = true;
        _blocked = false;
      });
      return;
    }
    final avail = await _controller.biometricAvailability();
    if (!mounted) return;
    setState(() {
      _integrity = verdict;
      _needsIntegrityAck = false;
      _offerBiometric = avail == BiometricAvailability.available;
      _status = _offerBiometric
          ? 'Authenticate with biometrics or enter PIN'
          : 'Enter PIN (secure-element sealed blob)';
    });
    await _refreshLockout();
  }

  void _ackIntegrityUnknown() {
    setState(() {
      _integrityAcked = true;
      _needsIntegrityAck = false;
      _status = 'Checking device integrity…';
    });
    _bootstrap();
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
    if (_pinSubmitting || _lockoutRemaining > Duration.zero) return;
    setState(() => _pinSubmitting = true);
    final pin = _pin.text;
    final id = widget.publicId ?? FixtureIdentityFfi.fixturePublicId;
    try {
      final sealed = await _store.load(id);
      final publicId = await _controller.unsealWithPin(sealed, pin);
      if (!mounted) return;
      _pin.clear();
      widget.onUnlocked(publicId);
    } on PinLockoutException catch (e) {
      if (!mounted) return;
      setState(() {
        _lockoutRemaining = e.remaining;
        _status = e.message;
      });
    } on IdentityStoreException catch (e) {
      if (!mounted) return;
      if (e.code == 'NOT_FOUND') {
        setState(() => _status = 'No sealed identity yet — continue to create');
        return;
      }
      await _refreshLockout();
      if (!mounted) return;
      setState(() {
        if (_lockoutRemaining > Duration.zero) {
          _status = PinLockoutException(_lockoutRemaining).message;
        } else {
          _status = e.message;
        }
      });
    } on Object {
      if (!mounted) return;
      setState(() => _status = 'Unlock failed');
    } finally {
      if (mounted) setState(() => _pinSubmitting = false);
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
    if (_needsIntegrityAck && _integrity != null) {
      return IntegrityUnknownScreen(
        verdict: _integrity!,
        onAcknowledge: _ackIntegrityUnknown,
      );
    }

    final locked = _lockoutRemaining > Duration.zero;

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
              enabled: !locked,
              decoration: const InputDecoration(
                labelText: 'PIN',
                helperText: 'Fallback / required for unseal — never logged',
                border: OutlineInputBorder(),
              ),
            ),
            const SizedBox(height: 12),
            FilledButton(
              key: const Key('unlock-pin-submit'),
              onPressed: locked || _pinSubmitting ? null : _onPinUnlock,
              child: Text(locked ? 'Locked — wait' : 'Unlock with PIN'),
            ),
            const SizedBox(height: 8),
            TextButton(
              key: const Key('unlock-first-run'),
              onPressed: _continueFirstRun,
              child: const Text('First run — continue without unlock'),
            ),
            const SizedBox(height: 16),
            Text(_status, key: const Key('unlock-status')),
            if (locked)
              Padding(
                padding: const EdgeInsets.only(top: 8),
                child: Text(
                  key: const Key('unlock-lockout'),
                  'Lockout active (${_lockoutRemaining.inSeconds}s). '
                  'Auto-wipe after N failures is not enabled (see TASK-088 residual).',
                  style: Theme.of(context).textTheme.bodySmall,
                ),
              ),
          ],
        ),
      ),
    );
  }
}
