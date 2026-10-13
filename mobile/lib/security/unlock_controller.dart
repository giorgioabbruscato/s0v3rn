import 'dart:typed_data';

import '../identity/identity_ffi_bridge.dart';
import 'biometric_gate.dart';
import 'device_integrity.dart';

/// Phase 5 unlock orchestration (FEAT-060 / ADR-001).
///
/// Order: integrity gate → optional biometric → PIN unseal via Rust FFI.
/// Secure-element path = OS Keychain/Keystore sealed-blob store (caller).
/// Biometric never replaces PIN for AEAD; it only gates the unlock UX.
class UnlockController {
  UnlockController({
    required this.integrity,
    required this.biometric,
    required this.ffi,
  });

  final DeviceIntegrityChecker integrity;
  final BiometricGate biometric;
  final IdentityFfiBridge ffi;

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

  /// PIN unseal of an already-loaded sealed blob (Rust). Never logs PIN.
  Future<String> unsealWithPin(Uint8List sealedBlob, String pin) {
    return ffi.unseal(sealedBlob, pin);
  }
}
