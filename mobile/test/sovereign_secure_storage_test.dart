import 'package:flutter_secure_storage/flutter_secure_storage.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/identity/sovereign_secure_storage.dart';

void main() {
  test('Android options are explicit Keystore AES-GCM (not bare defaults drift)',
      () {
    final map = SovereignSecureStorage.androidOptions.toMap();
    expect(map['keyCipherAlgorithm'],
        'RSA_ECB_OAEPwithSHA_256andMGF1Padding');
    expect(map['storageCipherAlgorithm'], 'AES_GCM_NoPadding');
    expect(map['storageNamespace'], 'chat.sovereign.secure');
    expect(map['preferencesKeyPrefix'], 'sov');
    expect(map['migrateOnAlgorithmChange'], 'true');
    expect(map['migrateWithBackup'], 'true');
    expect(map['resetOnError'], 'true');
    expect(map['enforceBiometrics'], 'false');
  });

  test('iOS options keep first_unlock_this_device', () {
    final map = SovereignSecureStorage.iosOptions.toMap();
    expect(
      map['accessibility'],
      KeychainAccessibility.first_unlock_this_device.name,
    );
  });

  test('create() returns configured FlutterSecureStorage', () {
    final s = SovereignSecureStorage.create();
    expect(s, isA<FlutterSecureStorage>());
  });
}
