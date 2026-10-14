import 'dart:typed_data';

import '../identity/identity_ffi_bridge.dart';
import '../identity/sealed_identity_store.dart';
import 'biometric_gate.dart';
import 'device_integrity.dart';
import 'pin_lockout.dart';

/// Phase 5 unlock orchestration (FEAT-060 / ADR-001 / TASK-088).
///
/// Order: integrity gate → optional biometric → PIN lockout check → PIN unseal
/// via Rust FFI. Secure-element path = OS Keychain/Keystore sealed-blob store
/// (caller). Biometric never replaces PIN for AEAD; it only gates the unlock UX.
///
/// Example:
/// ```dart
/// final id = await controller.unsealWithPin(sealed, pin);
/// ```
///
/// Errors: [PinLockoutException] while locked; [IdentityStoreException] on
/// AEAD/keystore failure. Never logs PIN or PIN-derived material.
class UnlockController {
  UnlockController({
    required this.integrity,
    required this.biometric,
    required this.ffi,
    PinAttemptStore? attemptStore,
    PinLockoutPolicy? policy,
    DateTime Function()? clock,
  })  : attemptStore = attemptStore ?? MemoryPinAttemptStore(),
        policy = policy ?? const PinLockoutPolicy(),
        _clock = clock ?? DateTime.now;

  final DeviceIntegrityChecker integrity;
  final BiometricGate biometric;
  final IdentityFfiBridge ffi;
  final PinAttemptStore attemptStore;
  final PinLockoutPolicy policy;
  final DateTime Function() _clock;

  /// Run integrity check. Blocked when compromised.
  Future<IntegrityVerdict> gateIntegrity({bool strict = true}) {
    return integrity.check(strict: strict);
  }

  /// Offer biometric; returns whether biometric step succeeded.
  ///
  /// On [BiometricResult.unavailable] / failed, caller shows PIN fallback.
  Future<BiometricResult> tryBiometric({
    String reason = 'Unlock SovereignChat',
  }) {
    return biometric.authenticate(reason: reason);
  }

  Future<BiometricAvailability> biometricAvailability() {
    return biometric.availability();
  }

  /// Remaining lockout, or [Duration.zero] if unlock may proceed.
  Future<Duration> remainingLockout() async {
    final state = await attemptStore.load();
    return _remaining(state);
  }

  /// PIN unseal of an already-loaded sealed blob (Rust). Never logs PIN.
  ///
  /// Enforces progressive lockout (TASK-088). Wrong PIN increments the
  /// counter; success clears persisted attempt state.
  Future<String> unsealWithPin(Uint8List sealedBlob, String pin) async {
    final state = await attemptStore.load();
    final remaining = _remaining(state);
    if (remaining > Duration.zero) {
      throw PinLockoutException(
        remaining,
        failedAttempts: state.failedAttempts,
      );
    }

    try {
      final publicId = await ffi.unseal(sealedBlob, pin);
      await attemptStore.clear();
      return publicId;
    } on IdentityStoreException catch (e) {
      if (_countsAsFailedPin(e)) {
        await _recordFailure(state);
      }
      rethrow;
    }
  }

  Duration _remaining(PinAttemptState state) {
    final until = state.unlockAvailableAtMs;
    if (until == null) return Duration.zero;
    final delta = until - _clock().millisecondsSinceEpoch;
    if (delta <= 0) return Duration.zero;
    return Duration(milliseconds: delta);
  }

  bool _countsAsFailedPin(IdentityStoreException e) {
    // AEAD_FAILED and NATIVE_MISSING are not brute-force signals equally, but
    // wrong PIN is AEAD_FAILED. Do not count NOT_FOUND / BACKEND.
    return e.code == 'AEAD_FAILED';
  }

  Future<void> _recordFailure(PinAttemptState prior) async {
    final nextCount = prior.failedAttempts + 1;
    final delay = policy.delayAfterFailures(nextCount);
    final until = _clock().add(delay).millisecondsSinceEpoch;
    await attemptStore.save(
      PinAttemptState(
        failedAttempts: nextCount,
        unlockAvailableAtMs: until,
      ),
    );
  }
}
