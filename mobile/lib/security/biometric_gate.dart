import 'package:local_auth/local_auth.dart';

/// Biometric unlock gate (FEAT-060 / TASK-095). Never handles PIN or sealed blobs.
///
/// **Invariant:** biometric success never unseals identity. PIN remains the
/// AEAD root via [IdentityFfiBridge.unseal]. Biometric-bound Keystore wrap is
/// intentionally **not** enabled (deferred) — OS prompt is session UX only.
///
/// CI / `flutter test` use [FixtureBiometricGate]. Production uses
/// [HostBiometricGate] → `local_auth` OS prompt.
enum BiometricAvailability {
  /// Device reports biometric hardware + enrollment.
  available,

  /// Hardware missing, not enrolled, or plugin unavailable.
  unavailable,

  /// Probe failed (treat as unavailable; fall back to PIN).
  unknown,
}

/// Result of a biometric prompt.
enum BiometricResult {
  /// User authenticated with the OS.
  success,

  /// User cancelled or failed; caller should offer PIN.
  failed,

  /// Biometrics not usable; use PIN / secure-element path.
  unavailable,
}

/// Platform biometric signal only — no cryptography.
abstract class BiometricGate {
  /// Whether biometric unlock should be offered.
  Future<BiometricAvailability> availability();

  /// Prompt the user. Must not log biometric templates or PIN.
  Future<BiometricResult> authenticate({String reason});
}

/// Deterministic gate for CI / widget tests.
class FixtureBiometricGate implements BiometricGate {
  FixtureBiometricGate({
    this.availabilityValue = BiometricAvailability.available,
    this.authenticateResult = BiometricResult.success,
  });

  BiometricAvailability availabilityValue;
  BiometricResult authenticateResult;

  @override
  Future<BiometricAvailability> availability() async => availabilityValue;

  @override
  Future<BiometricResult> authenticate({
    String reason = 'Unlock SovereignChat',
  }) async {
    if (availabilityValue != BiometricAvailability.available) {
      return BiometricResult.unavailable;
    }
    return authenticateResult;
  }
}

/// Thin wrapper so tests can inject a fake without binding the plugin.
abstract class LocalAuthDriver {
  Future<bool> deviceSupportsBiometrics();
  Future<bool> isDeviceSupported();
  Future<List<BiometricType>> getAvailableBiometrics();
  Future<bool> authenticate({required String localizedReason});
}

/// Production driver over [`local_auth`](https://pub.dev/packages/local_auth).
class PluginLocalAuthDriver implements LocalAuthDriver {
  PluginLocalAuthDriver({LocalAuthentication? auth})
      : _auth = auth ?? LocalAuthentication();

  final LocalAuthentication _auth;

  @override
  Future<bool> deviceSupportsBiometrics() => _auth.canCheckBiometrics;

  @override
  Future<bool> isDeviceSupported() => _auth.isDeviceSupported();

  @override
  Future<List<BiometricType>> getAvailableBiometrics() =>
      _auth.getAvailableBiometrics();

  @override
  Future<bool> authenticate({required String localizedReason}) {
    // biometricOnly: do not accept device PIN/pattern here — app PIN is AEAD root.
    return _auth.authenticate(
      localizedReason: localizedReason,
      biometricOnly: true,
      sensitiveTransaction: true,
    );
  }
}

/// Host / device path: real OS biometric prompt via `local_auth` (TASK-095).
///
/// Returns [BiometricAvailability.unavailable] when hardware is missing, not
/// enrolled, or the plugin throws (CI hosts, simulators). Cancel/failure →
/// [BiometricResult.failed] so unlock UI falls back to PIN.
class HostBiometricGate implements BiometricGate {
  HostBiometricGate({LocalAuthDriver? driver})
      : _driver = driver ?? PluginLocalAuthDriver();

  final LocalAuthDriver _driver;

  @override
  Future<BiometricAvailability> availability() async {
    try {
      final supported = await _driver.isDeviceSupported();
      final can = await _driver.deviceSupportsBiometrics();
      if (!supported || !can) return BiometricAvailability.unavailable;
      final enrolled = await _driver.getAvailableBiometrics();
      if (enrolled.isEmpty) return BiometricAvailability.unavailable;
      return BiometricAvailability.available;
    } on Object {
      return BiometricAvailability.unavailable;
    }
  }

  @override
  Future<BiometricResult> authenticate({
    String reason = 'Unlock SovereignChat',
  }) async {
    try {
      final avail = await availability();
      if (avail != BiometricAvailability.available) {
        return BiometricResult.unavailable;
      }
      final ok = await _driver.authenticate(localizedReason: reason);
      return ok ? BiometricResult.success : BiometricResult.failed;
    } on Object {
      // Includes user cancel / LocalAuthException — PIN fallback.
      return BiometricResult.failed;
    }
  }
}
