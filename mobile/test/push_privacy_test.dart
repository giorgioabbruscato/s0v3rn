import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/push/notification_settings_screen.dart';
import 'package:sovereignchat/push/push_payload.dart';
import 'package:sovereignchat/push/push_registration.dart';

void main() {
  test('wake-only payload allowlist rejects plaintext previews (ADR-003)', () {
    expect(
      PushPayload.validateWakeOnly({'type': 'wake', 'device_hint': 'opaque'}),
      isTrue,
    );
    expect(
      PushPayload.validateWakeOnly({
        'type': 'wake',
        'sealed': 'base64opaque==',
      }),
      isTrue,
    );
    expect(
      PushPayload.validateWakeOnly({
        'type': 'wake',
        'body': 'Hello Alice',
      }),
      isFalse,
    );
    expect(
      PushPayload.validateWakeOnly({
        'type': 'wake',
        'title': 'Alice',
        'message': 'secret',
      }),
      isFalse,
    );
    expect(
      PushPayload.buildLocalNotification(
        contactLabel: 'Alice',
        plaintextPreview: 'hi',
      ).body,
      isNot(contains('hi')),
    );
  });

  test('register push token is opaque; never includes message body', () async {
    final client = FixturePushClient();
    final reg = await client.register(
      deviceId: 'dev-1',
      pushToken: 'fcm-opaque-token',
    );
    expect(reg.ok, isTrue);
    expect(client.lastRequest?['push_token'], 'fcm-opaque-token');
    expect(client.lastRequest?.containsKey('body'), isFalse);
    expect(client.lastRequest?.containsKey('preview'), isFalse);
  });

  test('FCM/APNs stub token sources register without body fields', () async {
    final client = FixturePushClient();
    final fcm = PushRegistrar(
      client: client,
      tokenSource: StubFcmTokenSource(),
    );
    final ok = await fcm.registerDevice('dev-fcm');
    expect(ok.ok, isTrue);
    expect(client.lastRequest?['push_token'], startsWith('fcm-stub'));
    expect(client.lastRequest?.containsKey('body'), isFalse);

    final apns = PushRegistrar(
      client: client,
      tokenSource: StubApnsTokenSource(),
    );
    final ok2 = await apns.registerDevice('dev-apns');
    expect(ok2.ok, isTrue);
    expect(client.lastRequest?['push_token'], startsWith('apns-stub'));
  });

  test('muted conversation suppresses local notify', () {
    final policy = PushNotifyPolicy(mutedConversationIds: {'c-muted'});
    expect(policy.shouldNotify('c-muted'), isFalse);
    expect(policy.shouldNotify('c-open'), isTrue);
  });

  testWidgets('settings screen permission denied shows polling banner', (
    tester,
  ) async {
    await tester.pumpWidget(
      MaterialApp(
        home: NotificationSettingsScreen(
          controller: NotificationSettingsController(
            permissionGranted: false,
            pushEnabled: false,
          ),
        ),
      ),
    );
    expect(find.byKey(const Key('push-settings')), findsOneWidget);
    expect(find.byKey(const Key('push-polling-only')), findsOneWidget);
  });
}
