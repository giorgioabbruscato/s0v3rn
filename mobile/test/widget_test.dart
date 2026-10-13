import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/main.dart';

void main() {
  testWidgets('app boots to verification screen', (tester) async {
    await tester.pumpWidget(const SovereignChatApp());
    await tester.pumpAndSettle();
    expect(find.text('Verify contact'), findsOneWidget);
  });
}
