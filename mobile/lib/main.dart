import 'package:flutter/material.dart';

import 'identity/identity_ffi_bridge.dart';
import 'invite/invite_link_listener.dart';
import 'security/biometric_gate.dart';
import 'security/device_integrity.dart';
import 'security/gated_home.dart';
import 'security/screen_privacy_guard.dart';
import 'security/secure_pin_attempt_store.dart';
import 'security/unlock_controller.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  runApp(const SovereignChatApp());
}

class SovereignChatApp extends StatelessWidget {
  const SovereignChatApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'SovereignChat',
      theme: ThemeData(
        colorScheme: ColorScheme.fromSeed(seedColor: const Color(0xFF1B5E4B)),
        useMaterial3: true,
      ),
      // FEAT-060: integrity + biometric/PIN unlock before home.
      // Soft gap: Host* gates need platform plugins on device lab; absent → PIN path.
      // TASK-092: obscure UI in app switcher / inactive (plus native FLAG_SECURE).
      home: ScreenPrivacyGuard(
        // TASK-098: capture App / Universal Links before unlock; confirm after.
        child: InviteLinkListener(
          child: GatedHome(
            controller: UnlockController(
              integrity: HostIntegrityChecker(),
              biometric: HostBiometricGate(),
              // TASK-087: native FFI; fixture fallback only in debug.
              ffi: IdentityFfiBridge.forApp(),
              // TASK-088: persist attempt counters across process kill.
              attemptStore: SecurePinAttemptStore(),
            ),
            useSecureStore: true,
          ),
        ),
      ),
    );
  }
}
