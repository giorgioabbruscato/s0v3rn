import 'dart:typed_data';

import 'package:flutter/material.dart';

import 'chat/conversation_list_screen.dart';
import 'chat/conversation_service.dart';
import 'chat/conversation_store.dart';
import 'chat/message_crypto_bridge.dart';
import 'chat/sealed_blob_backend.dart';
import 'chat/sealed_conversation_store.dart';
import 'devices/devices_screen.dart';
import 'identity/identity_screen.dart';
import 'safety/mute_block_store.dart';
import 'security/session_data_wiper.dart';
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
    this.conversationStore,
    this.safetyStore,
    this.useSealedPersistence = false,
    this.onLockRequested,
  });

  final Widget? identity;
  final Widget? verification;
  final Widget? chat;
  final Widget? devices;

  /// Optional shared conversation service (tests / DI).
  final ConversationService? conversationService;

  /// Optional store DI (tests). When null and [useSealedPersistence], uses
  /// Keystore-sealed [SealedConversationStore].
  final ConversationStore? conversationStore;

  final MuteBlockStore? safetyStore;

  /// When true (production via [GatedHome]), use Keystore-sealed durable stores.
  /// Tests leave this false (memory) unless they inject a sealed backend.
  final bool useSealedPersistence;

  /// Called when user locks the session (returns to unlock).
  final VoidCallback? onLockRequested;

  @override
  State<HomeShell> createState() => _HomeShellState();
}

class _HomeShellState extends State<HomeShell> with WidgetsBindingObserver {
  int _index = 0;
  late final ConversationStore _store;
  late final MuteBlockStore _safety;
  late final ConversationService _conversations;
  late final SessionDataWiper _wiper;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    if (widget.conversationStore != null) {
      _store = widget.conversationStore!;
    } else if (widget.useSealedPersistence) {
      _store = SealedConversationStore(
        backend: SecureStorageSealedBlobBackend(),
      );
    } else {
      _store = MemoryConversationStore();
    }
    if (widget.safetyStore != null) {
      _safety = widget.safetyStore!;
    } else if (widget.useSealedPersistence) {
      final sealed = SealedMuteBlockStore(
        backend: SecureStorageSealedBlobBackend(),
      );
      _safety = sealed;
      sealed.ensureLoaded();
    } else {
      _safety = MuteBlockStore();
    }
    _conversations = widget.conversationService ??
        ConversationService(
          store: _store,
          crypto: MessageCryptoBridge.forApp(),
          transport: FixtureConversationTransport(),
        );
    _wiper = SessionDataWiper(conversations: _store, safety: _safety);
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.paused ||
        state == AppLifecycleState.inactive) {
      _wiper.onLock();
    }
  }

  Future<void> _lockSession() async {
    await _wiper.onLock();
    widget.onLockRequested?.call();
  }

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
      appBar: AppBar(
        title: const Text('SovereignChat'),
        actions: [
          IconButton(
            key: const Key('session-lock'),
            tooltip: 'Lock',
            onPressed: _lockSession,
            icon: const Icon(Icons.lock_outline),
          ),
        ],
      ),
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
