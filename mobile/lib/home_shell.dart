import 'dart:typed_data';

import 'package:flutter/material.dart';

import 'chat/conversation_list_screen.dart';
import 'chat/conversation_service.dart';
import 'chat/conversation_store.dart';
import 'chat/message_crypto_bridge.dart';
import 'devices/devices_screen.dart';
import 'identity/identity_screen.dart';
import 'verification/models.dart';
import 'verification/verification_screen.dart';

/// M5/M9 home: Identity · Verification · Chat · Devices (FEAT-051 / FEAT-059).
///
/// Chat tab is conversation UI (FEAT-070), replacing ciphertext smoke.
class HomeShell extends StatefulWidget {
  const HomeShell({
    super.key,
    this.identity,
    this.verification,
    this.chat,
    this.devices,
    this.conversationService,
  });

  final Widget? identity;
  final Widget? verification;
  final Widget? chat;
  final Widget? devices;

  /// Optional shared conversation service (tests / DI).
  final ConversationService? conversationService;

  @override
  State<HomeShell> createState() => _HomeShellState();
}

class _HomeShellState extends State<HomeShell> {
  int _index = 0;
  late final ConversationService _conversations = widget.conversationService ??
      ConversationService(
        store: MemoryConversationStore(),
        // TASK-087: native message seal; fixture fallback only in debug.
        crypto: MessageCryptoBridge.forApp(),
        transport: FixtureConversationTransport(),
      );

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
      widget.chat ?? ConversationListScreen(service: _conversations),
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
