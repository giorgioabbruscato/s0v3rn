import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/security/screen_privacy_guard.dart';

void main() {
  testWidgets('shows overlay when app is inactive / paused', (tester) async {
    await tester.pumpWidget(
      const MaterialApp(
        home: ScreenPrivacyGuard(
          child: Scaffold(body: Text('secret-ui')),
        ),
      ),
    );
    expect(find.byKey(const Key('screen-privacy-overlay')), findsNothing);
    expect(find.text('secret-ui'), findsOneWidget);

    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.inactive);
    await tester.pump();
    expect(find.byKey(const Key('screen-privacy-overlay')), findsOneWidget);

    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
    await tester.pump();
    expect(find.byKey(const Key('screen-privacy-overlay')), findsNothing);
  });

  testWidgets('disabled guard never obscures (tests)', (tester) async {
    await tester.pumpWidget(
      const MaterialApp(
        home: ScreenPrivacyGuard(
          enabled: false,
          child: Scaffold(body: Text('visible')),
        ),
      ),
    );
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.paused);
    await tester.pump();
    expect(find.byKey(const Key('screen-privacy-overlay')), findsNothing);
  });
}
