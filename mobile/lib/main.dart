import 'dart:typed_data';

import 'package:flutter/material.dart';

import 'verification/models.dart';
import 'verification/verification_screen.dart';

void main() {
  runApp(const SovereignChatApp());
}

class SovereignChatApp extends StatelessWidget {
  const SovereignChatApp({super.key});

  @override
  Widget build(BuildContext context) {
    // Demo local verifying key (32 bytes). Production loads from Rust FFI.
    final localVk = Uint8List.fromList(List<int>.generate(32, (i) => i + 1));
    return MaterialApp(
      title: 'SovereignChat',
      theme: ThemeData(
        colorScheme: ColorScheme.fromSeed(seedColor: const Color(0xFF1B5E4B)),
        useMaterial3: true,
      ),
      // FEAT-045: default scan uses live mobile_scanner; CI/tests inject simulate.
      home: VerificationScreen(
        localVerifyingKey: localVk,
        bridge: FixtureVerificationBridge(),
      ),
    );
  }
}
