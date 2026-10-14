import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/security/sensitive_clipboard.dart';

class _FakeHost implements SensitiveClipboardHost {
  String? lastText;
  int? lastExpire;
  int clearCount = 0;

  @override
  Future<void> setSensitive(String text, {required int expireSeconds}) async {
    lastText = text;
    lastExpire = expireSeconds;
  }

  @override
  Future<void> clear() async {
    clearCount++;
    lastText = null;
  }
}

void main() {
  tearDown(() {
    SensitiveClipboard.debugOverride = null;
  });

  test('copy publicId marks sensitive with ttl', () async {
    final host = _FakeHost();
    final clip = SensitiveClipboard(
      host: host,
      ttl: const Duration(seconds: 45),
    );
    await clip.copy(
      kind: SensitiveClipboardKind.publicId,
      text: '  Sov_alice  ',
    );
    expect(host.lastText, 'Sov_alice');
    expect(host.lastExpire, 45);
  });

  test('copy inviteLink and deviceOffer allowed', () async {
    final host = _FakeHost();
    final clip = SensitiveClipboard(host: host);
    await clip.copy(
      kind: SensitiveClipboardKind.inviteLink,
      text: 'sovereign://u/Sov_x',
    );
    expect(host.lastText, 'sovereign://u/Sov_x');
    await clip.copy(
      kind: SensitiveClipboardKind.deviceOffer,
      text: 'sovdev1:abc',
    );
    expect(host.lastText, 'sovdev1:abc');
  });

  test('clear empties host', () async {
    final host = _FakeHost();
    final clip = SensitiveClipboard(host: host);
    await clip.copy(
      kind: SensitiveClipboardKind.publicId,
      text: 'Sov_z',
    );
    await clip.clear();
    expect(host.clearCount, 1);
    expect(host.lastText, isNull);
  });

  test('auto-clear after ttl', () async {
    final host = _FakeHost();
    final clip = SensitiveClipboard(
      host: host,
      ttl: const Duration(milliseconds: 20),
    );
    await clip.copy(
      kind: SensitiveClipboardKind.publicId,
      text: 'Sov_ttl',
    );
    await Future<void>.delayed(const Duration(milliseconds: 60));
    expect(host.clearCount, greaterThanOrEqualTo(1));
  });

  test('warning message present for UX', () {
    expect(SensitiveClipboard.warningMessage, contains('expires'));
    expect(SensitiveClipboard.warningMessage, contains('untrusted'));
  });

  test('no recovery kind in enum allowlist', () {
    final names = SensitiveClipboardKind.values.map((e) => e.name).toSet();
    expect(names.contains('recovery'), isFalse);
    expect(names.contains('mnemonic'), isFalse);
    expect(names.contains('pin'), isFalse);
    expect(names, containsAll(['publicId', 'inviteLink', 'deviceOffer']));
  });
}
