/// Register opaque device push token with home node (FEAT-072).
///
/// Example:
/// ```dart
/// await client.register(deviceId: 'd1', pushToken: token);
/// ```
///
/// Errors: PUSH_REGISTER_FAILED (safe message).
///
/// Security: token is a device secret; never log; never attach message body.
abstract class PushRegistrationClient {
  Future<PushRegisterResult> register({
    required String deviceId,
    required String pushToken,
  });
}

class PushRegisterResult {
  const PushRegisterResult({required this.ok, this.message});
  final bool ok;
  final String? message;
}

/// CI fixture — records request shape without network.
class FixturePushClient implements PushRegistrationClient {
  Map<String, String>? lastRequest;
  bool fail = false;

  @override
  Future<PushRegisterResult> register({
    required String deviceId,
    required String pushToken,
  }) async {
    lastRequest = {
      'device_id': deviceId,
      'push_token': pushToken,
    };
    if (fail) {
      return const PushRegisterResult(
        ok: false,
        message: 'Push registration failed',
      );
    }
    return const PushRegisterResult(ok: true);
  }
}

/// Designed FCM/APNs token source (device lab soft gap for real OS tokens).
abstract class PlatformPushTokenSource {
  /// Opaque provider token; never log.
  Future<String?> fetchToken();

  /// `fcm` | `apns` | `stub`.
  String get providerId;
}

/// In-repo stub — returns a deterministic opaque token for CI design tests.
class StubFcmTokenSource implements PlatformPushTokenSource {
  @override
  String get providerId => 'fcm';

  @override
  Future<String?> fetchToken() async => 'fcm-stub-opaque-token';
}

/// In-repo stub for APNs design path (no device).
class StubApnsTokenSource implements PlatformPushTokenSource {
  @override
  String get providerId => 'apns';

  @override
  Future<String?> fetchToken() async => 'apns-stub-opaque-token';
}

/// Registers using [PlatformPushTokenSource] + [PushRegistrationClient].
class PushRegistrar {
  PushRegistrar({required this.client, required this.tokenSource});

  final PushRegistrationClient client;
  final PlatformPushTokenSource tokenSource;

  Future<PushRegisterResult> registerDevice(String deviceId) async {
    final token = await tokenSource.fetchToken();
    if (token == null || token.isEmpty) {
      return const PushRegisterResult(
        ok: false,
        message: 'Push registration failed',
      );
    }
    return client.register(deviceId: deviceId, pushToken: token);
  }
}
