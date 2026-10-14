import 'package:flutter/material.dart';

import '../home_shell.dart';
import '../identity/identity_ffi_bridge.dart';
import '../identity/memory_sealed_store.dart';
import '../identity/sealed_identity_store.dart';
import '../identity/secure_sealed_store.dart';
import '../invite/pending_invite_host.dart';
import 'biometric_gate.dart';
import 'device_integrity.dart';
import 'secure_pin_attempt_store.dart';
import 'unlock_controller.dart';
import 'unlock_screen.dart';

/// App entry that enforces integrity + unlock before [HomeShell] (FEAT-060).
class GatedHome extends StatefulWidget {
  const GatedHome({
    super.key,
    this.controller,
    this.store,
    this.publicId,
    this.useSecureStore = false,
    this.skipUnlockForTests = false,
  });

  final UnlockController? controller;
  final SealedIdentityStore? store;
  final String? publicId;

  /// When true and [store] is null, use Keychain/Keystore-backed store.
  final bool useSecureStore;

  /// When true, skip straight to [HomeShell] (narrow widget tests).
  final bool skipUnlockForTests;

  @override
  State<GatedHome> createState() => _GatedHomeState();
}

class _GatedHomeState extends State<GatedHome> {
  String? _unlockedId;

  SealedIdentityStore get _store =>
      widget.store ??
      (widget.useSecureStore ? SecureSealedStore() : MemorySealedStore());

  void _lock() {
    setState(() => _unlockedId = null);
  }

  @override
  Widget build(BuildContext context) {
    if (widget.skipUnlockForTests || _unlockedId != null) {
      final shell = HomeShell(
        // Tests that skip unlock keep memory stores; production uses sealed.
        useSealedPersistence: !widget.skipUnlockForTests,
        onLockRequested: widget.skipUnlockForTests ? null : _lock,
      );
      if (widget.skipUnlockForTests || _unlockedId == null) {
        return shell;
      }
      // TASK-098: unlock-then-confirm — never silent add from invite links.
      return PendingInviteHost(
        localPublicId: _unlockedId!,
        child: shell,
      );
    }
    return UnlockScreen(
      controller: widget.controller ??
          UnlockController(
            integrity: FixtureIntegrityChecker(),
            biometric: FixtureBiometricGate(),
            // TASK-087: native in release; debug may fall back to fixture.
            ffi: IdentityFfiBridge.forApp(),
            attemptStore: SecurePinAttemptStore(),
          ),
      store: _store,
      publicId: widget.publicId ?? FixtureIdentityFfi.fixturePublicId,
      useSecureStore: widget.useSecureStore,
      onUnlocked: (id) => setState(() => _unlockedId = id),
    );
  }
}
