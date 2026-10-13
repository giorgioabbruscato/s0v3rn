import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/home_shell.dart';
import 'package:sovereignchat/identity/identity_ffi_bridge.dart';
import 'package:sovereignchat/identity/identity_screen.dart';
import 'package:sovereignchat/identity/memory_sealed_store.dart';

void main() {
  testWidgets('app home shell boots with identity tab', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        home: HomeShell(
          identity: IdentityScreen(
            ffi: FixtureIdentityFfi(),
            store: MemorySealedStore(),
            useSecureStore: false,
          ),
          verification: const Scaffold(body: Text('Verify contact')),
          chat: const Scaffold(body: Text('chat')),
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('identity-create')), findsOneWidget);
    await tester.tap(find.byKey(const Key('nav-verify')));
    await tester.pumpAndSettle();
    expect(find.text('Verify contact'), findsOneWidget);
  });
}
