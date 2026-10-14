import 'package:flutter_secure_storage/flutter_secure_storage.dart';

/// Shared Keychain / Keystore options for SovereignChat (TASK-094 / MASVS-STORAGE-1).
///
/// Uses `flutter_secure_storage` **v11** Keystore-backed ciphers (EncryptedSharedPreferences
/// backend removed upstream). Algorithms are set explicitly — never rely on
/// unspecified `AndroidOptions()` call-site defaults drifting across upgrades.
///
/// Example:
/// ```dart
/// final storage = SovereignSecureStorage.create();
/// await storage.write(key: 'k', value: 'opaque');
/// ```
///
/// Security: stores opaque sealed blobs / attempt counters only — never PIN or
/// mnemonic. Biometric-gated Keystore (`AndroidOptions.biometric`) is deferred
/// to TASK-095 (PIN remains AEAD root).
///
/// Migration: see `_config/secure-storage-migration.md`. Changing
/// [storageNamespace] or [preferencesKeyPrefix] orphans prior values — keep
/// stable unless a coordinated re-enroll is planned.
class SovereignSecureStorage {
  SovereignSecureStorage._();

  /// Stable Android Keystore + AES-GCM storage (API 23+).
  static const AndroidOptions androidOptions = AndroidOptions(
    resetOnError: true,
    migrateOnAlgorithmChange: true,
    migrateWithBackup: true,
    enforceBiometrics: false,
    keyCipherAlgorithm:
        KeyCipherAlgorithm.RSA_ECB_OAEPwithSHA_256andMGF1Padding,
    storageCipherAlgorithm: StorageCipherAlgorithm.AES_GCM_NoPadding,
    // Namespace isolates SovereignChat artifacts from other plugins using the
    // same dependency with different ciphers. First introduction of a non-null
    // namespace: beta installs may need one-time identity re-create (see migration note).
    storageNamespace: 'chat.sovereign.secure',
    preferencesKeyPrefix: 'sov',
  );

  /// iOS Keychain: available after first unlock, this device only.
  static const IOSOptions iosOptions = IOSOptions(
    accessibility: KeychainAccessibility.first_unlock_this_device,
  );

  /// Factory for production / app wiring.
  static FlutterSecureStorage create() {
    return const FlutterSecureStorage(
      aOptions: androidOptions,
      iOptions: iosOptions,
    );
  }
}
