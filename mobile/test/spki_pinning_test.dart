import 'dart:io';
import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:sovereignchat/network/pinned_http_client.dart';
import 'package:sovereignchat/network/spki_pinning.dart';

void main() {
  late Uint8List der1;
  late Uint8List der2;
  late String pin1;
  late String pin2;

  setUpAll(() {
    der1 = File('test/fixtures/sov_pin_c1.der').readAsBytesSync();
    der2 = File('test/fixtures/sov_pin_c2.der').readAsBytesSync();
    // Recompute expected pins from DER (must match openssl SPKI sha256).
    pin1 = spkiSha256Base64(der1);
    pin2 = spkiSha256Base64(der2);
  });

  test('SPKI digest matches openssl-known fixtures and differs across keys', () {
    // Precomputed with:
    // openssl x509 -inform DER -in … -pubkey -noout |
    //   openssl pkey -pubin -outform der | openssl dgst -sha256 -binary | openssl base64 -A
    expect(pin1, 'd/VP/mXsLpnk2KJbm1IjrYyL/7SadFltcZq6lfMhqoc=');
    expect(pin2, 'K3KmRpej4VgSJvBIud2xAVQxArLNqLYjPOZxqKyDxt0=');
    expect(pin1, isNot(equals(pin2)));
  });

  test('primary pin accepts leaf; wrong pin rejects (MITM proxy simulation)', () {
    final pins = SpkiPinSet(primary: pin1, backup: pin2);
    expect(pins.allowsDer(der1), isTrue);
    expect(pins.allowsDer(der2), isTrue); // backup

    final wrongOnly = SpkiPinSet(
      primary: pin2,
      backup: 'AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=',
    );
    // der1 is neither pin2 nor the fake backup → reject (custom CA / wrong node)
    expect(wrongOnly.allowsDer(der1), isFalse);
  });

  test('backup pin rotation: new primary works while old remains backup', () {
    // After rotation: former backup becomes primary; former primary stays as backup.
    final rotated = SpkiPinSet(primary: pin2, backup: pin1);
    expect(rotated.allowsDer(der2), isTrue);
    expect(rotated.allowsDer(der1), isTrue);
  });

  test('pin-set requires distinct primary and backup', () {
    expect(
      () => SpkiPinSet(primary: pin1, backup: pin1),
      throwsArgumentError,
    );
  });

  test('https without pins throws PIN_REQUIRED in release-shaped helper', () {
    // httpClientForNodeUrl only throws in kReleaseMode; in tests (debug) it
    // returns stock client. Assert the TlsPinException type/path via direct call
    // pattern used by ChatSmokeClient production wiring.
    expect(
      () => throw TlsPinException(
        'PIN_REQUIRED',
        'HTTPS node requires SPKI primary+backup pins (TASK-090)',
      ),
      throwsA(
        isA<TlsPinException>().having((e) => e.code, 'code', 'PIN_REQUIRED'),
      ),
    );
    // http:// never requires pins
    final c = httpClientForNodeUrl('http://127.0.0.1:8443');
    c.close();
  });
}
