import 'dart:typed_data';

import 'package:flutter/material.dart';

import 'chat/chat_smoke_screen.dart';
import 'devices/devices_screen.dart';
import 'identity/identity_screen.dart';
import 'verification/models.dart';
import 'verification/verification_screen.dart';

/// M5/M9 home: Identity · Verification · Chat · Devices (FEAT-051 / FEAT-059).
class HomeShell extends StatefulWidget {
  const HomeShell({
    super.key,
    this.identity,
    this.verification,
    this.chat,
    this.devices,
  });

  final Widget? identity;
  final Widget? verification;
  final Widget? chat;
  final Widget? devices;

  @override
  State<HomeShell> createState() => _HomeShellState();
}

class _HomeShellState extends State<HomeShell> {
  int _index = 0;

  @override
  Widget build(BuildContext context) {
    final localVk = Uint8List.fromList(List<int>.generate(32, (i) => i + 1));
    final pages = [
      widget.identity ?? const IdentityScreen(),
      widget.verification ??
          VerificationScreen(
            localVerifyingKey: localVk,
            bridge: FixtureVerificationBridge(),
          ),
      widget.chat ?? const ChatSmokeScreen(),
      widget.devices ?? const DevicesScreen(),
    ];
    return Scaffold(
      body: pages[_index],
      bottomNavigationBar: NavigationBar(
        selectedIndex: _index,
        onDestinationSelected: (i) => setState(() => _index = i),
        destinations: const [
          NavigationDestination(
            key: Key('nav-identity'),
            icon: Icon(Icons.key_outlined),
            label: 'Identity',
          ),
          NavigationDestination(
            key: Key('nav-verify'),
            icon: Icon(Icons.verified_user_outlined),
            label: 'Verify',
          ),
          NavigationDestination(
            key: Key('nav-chat'),
            icon: Icon(Icons.chat_bubble_outline),
            label: 'Chat',
          ),
          NavigationDestination(
            key: Key('nav-devices'),
            icon: Icon(Icons.devices_other_outlined),
            label: 'Devices',
          ),
        ],
      ),
    );
  }
}
