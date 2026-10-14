import 'package:flutter_secure_storage/flutter_secure_storage.dart';

import 'pin_lockout.dart';

/// Keychain/Keystore-backed PIN attempt counter (TASK-088).
///
/// Stores only `failedAttempts` and `unlockAvailableAtMs` — never PIN,
/// sealed blobs, or public ids.
class SecurePinAttemptStore implements PinAttemptStore {
  SecurePinAttemptStore({FlutterSecureStorage? storage})
      : _storage = storage ??
            const FlutterSecureStorage(
              aOptions: AndroidOptions(),
              iOptions: IOSOptions(
                accessibility: KeychainAccessibility.first_unlock_this_device,
              ),
            );

  final FlutterSecureStorage _storage;

  static const _kAttempts = 'sov.pin_lockout.failed_attempts';
  static const _kUntil = 'sov.pin_lockout.unlock_available_at_ms';

  @override
  Future<PinAttemptState> load() async {
    try {
      final a = await _storage.read(key: _kAttempts);
      final u = await _storage.read(key: _kUntil);
      return PinAttemptState(
        failedAttempts: int.tryParse(a ?? '') ?? 0,
        unlockAvailableAtMs: int.tryParse(u ?? ''),
      );
    } on Object {
      return const PinAttemptState();
    }
  }

  @override
  Future<void> save(PinAttemptState state) async {
    try {
      await _storage.write(
        key: _kAttempts,
        value: '${state.failedAttempts}',
      );
      if (state.unlockAvailableAtMs == null) {
        await _storage.delete(key: _kUntil);
      } else {
        await _storage.write(
          key: _kUntil,
          value: '${state.unlockAvailableAtMs}',
        );
      }
    } on Object {
      // Fail open on storage backend errors would weaken lockout; keep last
      // in-memory path via controller. Here we swallow — caller still has
      // in-process enforcement for the session.
    }
  }

  @override
  Future<void> clear() async {
    try {
      await _storage.delete(key: _kAttempts);
      await _storage.delete(key: _kUntil);
    } on Object {
      // ignore
    }
  }
}
