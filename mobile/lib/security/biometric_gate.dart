/// Biometric unlock gate (FEAT-060). Never handles PIN or sealed blobs.
///
/// # Soft gap (host / CI)
///
/// CI and `flutter test` use [FixtureBiometricGate]. On-device biometric OS
/// prompts require a host build with a platform plugin (e.g. `local_auth`)
/// wired behind [HostBiometricGate] — see
/// `_config/beta/feat-060-biometric-integrity-evidence.md`.
enum BiometricAvailability {
  /// Device reports biometric hardware + enrollment.
  available,

  /// Hardware missing, not enrolled, or host plugin not wired.
  unavailable,

  /// Probe failed (treat as unavailable; fall back to PIN).
  unknown,
}

/// Result of a biometric prompt.
enum BiometricResult {
  /// User authenticated.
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

/// Host / device path: MethodChannel stub until `local_auth` (or equivalent) is wired.
///
/// Returns [BiometricAvailability.unavailable] when the channel is absent (CI,
/// desktop, simulators without enrollment). Soft gap: replace channel impl with
/// real LocalAuthentication on beta device lab builds.
class HostBiometricGate implements BiometricGate {
  HostBiometricGate({this.channelInvoke});

  /// Optional injector for tests; production uses MethodChannel when wired.
  final Future<dynamic> Function(String method, [dynamic args])? channelInvoke;

  static const channelName = 'sovereign.biometric';

  @override
  Future<BiometricAvailability> availability() async {
    try {
      final invoke = channelInvoke;
      if (invoke == null) {
        return BiometricAvailability.unavailable;
      }
      final raw = await invoke('availability');
      if (raw == 'available') return BiometricAvailability.available;
      if (raw == 'unavailable') return BiometricAvailability.unavailable;
      return BiometricAvailability.unknown;
    } on Object {
      return BiometricAvailability.unavailable;
    }
  }

  @override
  Future<BiometricResult> authenticate({
    String reason = 'Unlock SovereignChat',
  }) async {
    try {
      final invoke = channelInvoke;
      if (invoke == null) {
        return BiometricResult.unavailable;
      }
      final raw = await invoke('authenticate', {'reason': reason});
      if (raw == true || raw == 'success') return BiometricResult.success;
      if (raw == 'unavailable') return BiometricResult.unavailable;
      return BiometricResult.failed;
    } on Object {
      return BiometricResult.unavailable;
    }
  }
}
