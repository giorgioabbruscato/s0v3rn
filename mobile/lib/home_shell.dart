import 'dart:typed_data';

import 'package:flutter/material.dart';

import 'chat/chat_smoke_screen.dart';
import 'identity/identity_screen.dart';
import 'verification/models.dart';
import 'verification/verification_screen.dart';

/// M5 beta home: Identity · Verification · Chat smoke (FEAT-051).
class HomeShell extends StatefulWidget {
  const HomeShell({
    super.key,
    this.identity,
    this.verification,
    this.chat,
  });

  final Widget? identity;
  final Widget? verification;
  final Widget? chat;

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
        ],
      ),
    );
  }
}
