import 'package:flutter_test/flutter_test.dart';
import 'package:local_auth/local_auth.dart';
import 'package:sovereignchat/security/biometric_gate.dart';

void main() {
  test('HostBiometricGate offers biometrics only when enrolled', () async {
    final driver = _FakeDriver(
      supported: true,
      canCheck: true,
      enrolled: [BiometricType.fingerprint],
      authOk: true,
    );
    final gate = HostBiometricGate(driver: driver);
    expect(await gate.availability(), BiometricAvailability.available);
    expect(await gate.authenticate(reason: 'test'), BiometricResult.success);
    expect(driver.authenticateCalls, 1);
  });

  test('cancel / false authenticate → failed (PIN fallback)', () async {
    final driver = _FakeDriver(
      supported: true,
      canCheck: true,
      enrolled: [BiometricType.face],
      authOk: false,
    );
    final gate = HostBiometricGate(driver: driver);
    expect(await gate.authenticate(), BiometricResult.failed);
  });

  test('no enrollment → unavailable (no silent success)', () async {
    final driver = _FakeDriver(
      supported: true,
      canCheck: true,
      enrolled: [],
      authOk: true,
    );
    final gate = HostBiometricGate(driver: driver);
    expect(await gate.availability(), BiometricAvailability.unavailable);
    expect(await gate.authenticate(), BiometricResult.unavailable);
    expect(driver.authenticateCalls, 0);
  });

  test('driver throw → failed (never invents success)', () async {
    final driver = _FakeDriver(throwOnAuth: true);
    final gate = HostBiometricGate(driver: driver);
    // Make availability pass so authenticate path is exercised.
    driver.supported = true;
    driver.canCheck = true;
    driver.enrolled = [BiometricType.fingerprint];
    expect(await gate.authenticate(), BiometricResult.failed);
  });
}

class _FakeDriver implements LocalAuthDriver {
  _FakeDriver({
    this.supported = false,
    this.canCheck = false,
    this.enrolled = const [],
    this.authOk = false,
    this.throwOnAuth = false,
  });

  bool supported;
  bool canCheck;
  List<BiometricType> enrolled;
  bool authOk;
  bool throwOnAuth;
  int authenticateCalls = 0;

  @override
  Future<bool> deviceSupportsBiometrics() async => canCheck;

  @override
  Future<bool> isDeviceSupported() async => supported;

  @override
  Future<List<BiometricType>> getAvailableBiometrics() async => enrolled;

  @override
  Future<bool> authenticate({required String localizedReason}) async {
    authenticateCalls++;
    if (throwOnAuth) throw StateError('user cancel');
    return authOk;
  }
}
