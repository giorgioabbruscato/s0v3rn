import 'package:flutter/material.dart';

import 'push_registration.dart';

/// Notification permission + enable/disable (FEAT-072).
///
/// Soft gap: real FCM/APNs plugins require device lab; CI uses controller state.
class NotificationSettingsController extends ChangeNotifier {
  NotificationSettingsController({
    this.permissionGranted = false,
    this.pushEnabled = false,
    PushRegistrationClient? client,
  }) : client = client ?? FixturePushClient();

  bool permissionGranted;
  bool pushEnabled;
  final PushRegistrationClient client;
  String? status;

  Future<void> requestPermission() async {
    permissionGranted = true;
    status = 'Permission granted';
    notifyListeners();
  }

  Future<void> setPushEnabled(bool value) async {
    if (value && !permissionGranted) {
      status = 'Permission required';
      notifyListeners();
      return;
    }
    if (value) {
      final res = await client.register(
        deviceId: 'local-device',
        pushToken: 'opaque-fixture-token',
      );
      if (!res.ok) {
        status = res.message ?? 'Push registration failed';
        pushEnabled = false;
        notifyListeners();
        return;
      }
    }
    pushEnabled = value;
    status = value ? 'Push enabled (wake-only)' : 'Polling only';
    notifyListeners();
  }
}

/// Settings UI for privacy-preserving push (ADR-003).
class NotificationSettingsScreen extends StatefulWidget {
  const NotificationSettingsScreen({
    super.key,
    required this.controller,
  });

  final NotificationSettingsController controller;

  @override
  State<NotificationSettingsScreen> createState() =>
      _NotificationSettingsScreenState();
}

class _NotificationSettingsScreenState
    extends State<NotificationSettingsScreen> {
  @override
  void initState() {
    super.initState();
    widget.controller.addListener(_onChange);
  }

  @override
  void dispose() {
    widget.controller.removeListener(_onChange);
    super.dispose();
  }

  void _onChange() => setState(() {});

  @override
  Widget build(BuildContext context) {
    final c = widget.controller;
    return Scaffold(
      key: const Key('push-settings'),
      appBar: AppBar(title: const Text('Notifications')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          const Text(
            'Push wakes the app only. Message content is never placed in '
            'FCM/APNs payloads (ADR-003).',
          ),
          if (!c.permissionGranted) ...[
            const SizedBox(height: 12),
            Container(
              key: const Key('push-polling-only'),
              padding: const EdgeInsets.all(12),
              color: Theme.of(context).colorScheme.surfaceContainerHighest,
              child: const Text(
                'Notifications permission denied — app stays usable with polling only.',
              ),
            ),
            const SizedBox(height: 8),
            FilledButton(
              key: const Key('push-request-permission'),
              onPressed: c.requestPermission,
              child: const Text('Grant permission'),
            ),
          ],
          SwitchListTile(
            key: const Key('push-enable-switch'),
            title: const Text('Wake-only push'),
            value: c.pushEnabled,
            onChanged: c.setPushEnabled,
          ),
          if (c.status != null) Text(c.status!),
        ],
      ),
    );
  }
}
