import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/home_shell.dart';
import 'package:sovereignchat/identity/identity_ffi_bridge.dart';
import 'package:sovereignchat/identity/identity_screen.dart';
import 'package:sovereignchat/identity/memory_sealed_store.dart';

void main() {
  testWidgets('home shell navigates Identity / Verify / Chat / Devices', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        home: HomeShell(
          identity: IdentityScreen(
            ffi: FixtureIdentityFfi(),
            store: MemorySealedStore(),
            useSecureStore: false,
          ),
          verification: const Scaffold(body: Text('verify-stub')),
          chat: const Scaffold(body: Text('chat-stub')),
          devices: const Scaffold(body: Text('devices-stub')),
        ),
      ),
    );
    expect(find.byKey(const Key('identity-create')), findsOneWidget);
    await tester.tap(find.byKey(const Key('nav-verify')));
    await tester.pumpAndSettle();
    expect(find.text('verify-stub'), findsOneWidget);
    await tester.tap(find.byKey(const Key('nav-chat')));
    await tester.pumpAndSettle();
    expect(find.text('chat-stub'), findsOneWidget);
    await tester.tap(find.byKey(const Key('nav-devices')));
    await tester.pumpAndSettle();
    expect(find.text('devices-stub'), findsOneWidget);
  });

  testWidgets('identity create + restore with memory store', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        home: IdentityScreen(
          ffi: FixtureIdentityFfi(),
          store: MemorySealedStore(),
          useSecureStore: false,
        ),
      ),
    );
    await tester.enterText(find.byKey(const Key('identity-pin')), '1234');
    await tester.tap(find.byKey(const Key('identity-create')));
    await tester.pumpAndSettle();
    expect(find.textContaining('Sov_m5_fixture'), findsOneWidget);
    await tester.tap(find.byKey(const Key('identity-restore')));
    await tester.pumpAndSettle();
    expect(find.textContaining('Restored'), findsOneWidget);
  });
}
