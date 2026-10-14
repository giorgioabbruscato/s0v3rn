import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/network/spki_pinning.dart';
import 'package:sovereignchat/settings/node_config.dart';
import 'package:sovereignchat/settings/node_settings_screen.dart';

void main() {
  test('parse https and local http; reject insecure remote without ack', () {
    expect(NodeConfig.parse('https://node.example:8443')?.baseUrl,
        'https://node.example:8443');
    expect(NodeConfig.parse('http://127.0.0.1:8443')?.allowInsecureHttp, isTrue);
    expect(NodeConfig.parse('http://evil.example'), isNull);
    expect(
      NodeConfig.parse('http://evil.example', acknowledgeInsecureHttp: true)
          ?.allowInsecureHttp,
      isTrue,
    );
    expect(NodeConfig.parse('not-a-url'), isNull);
  });

  test('parse https carries SPKI pin-set', () {
    final pins = SpkiPinSet(
      primary: 'AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=',
      backup: 'BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB=',
    );
    final cfg = NodeConfig.parse(
      'https://node.example:8443',
      tlsPins: pins,
    );
    expect(cfg?.tlsPins?.primary, pins.primary);
    expect(cfg?.tlsPins?.backup, pins.backup);
  });

  testWidgets('settings saves after healthy check with pins', (tester) async {
    final store = NodeConfigStore();
    await tester.pumpWidget(
      MaterialApp(
        home: NodeSettingsScreen(
          store: store,
          healthClient: FixtureNodeHealthClient(ok: true),
          initialUrl: 'https://node.example:8443',
        ),
      ),
    );
    await tester.enterText(
      find.byKey(const Key('node-pin-primary')),
      'AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=',
    );
    await tester.enterText(
      find.byKey(const Key('node-pin-backup')),
      'BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB=',
    );
    await tester.tap(find.byKey(const Key('node-save')));
    await tester.pumpAndSettle();
    expect(store.current?.baseUrl, 'https://node.example:8443');
    expect(store.current?.tlsPins?.primary, isNotEmpty);
    expect(find.byKey(const Key('node-settings-status')), findsOneWidget);
  });

  testWidgets('https without pins shows error and does not save', (tester) async {
    final store = NodeConfigStore();
    await tester.pumpWidget(
      MaterialApp(
        home: NodeSettingsScreen(
          store: store,
          healthClient: FixtureNodeHealthClient(ok: true),
          initialUrl: 'https://node.example:8443',
        ),
      ),
    );
    await tester.tap(find.byKey(const Key('node-save')));
    await tester.pumpAndSettle();
    expect(store.current, isNull);
    final err = tester.widget<Text>(find.byKey(const Key('node-settings-error')));
    expect(err.data, contains('SPKI'));
  });

  testWidgets('health fail shows error and does not save', (tester) async {
    final store = NodeConfigStore();
    await tester.pumpWidget(
      MaterialApp(
        home: NodeSettingsScreen(
          store: store,
          healthClient: FixtureNodeHealthClient(ok: false),
          initialUrl: 'https://node.example:8443',
        ),
      ),
    );
    await tester.enterText(
      find.byKey(const Key('node-pin-primary')),
      'AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=',
    );
    await tester.enterText(
      find.byKey(const Key('node-pin-backup')),
      'BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB=',
    );
    await tester.tap(find.byKey(const Key('node-save')));
    await tester.pumpAndSettle();
    expect(store.current, isNull);
    expect(find.byKey(const Key('node-settings-error')), findsOneWidget);
  });
}
