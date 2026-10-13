import 'dart:convert';
import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:sovereignchat/chat/chat_smoke_client.dart';

void main() {
  test('send + fetch ciphertext against mock node', () async {
    final cipher = Uint8List.fromList([0x01, 0x02, 0xaa]);
    final mock = MockClient((req) async {
      if (req.url.path == '/health') {
        return http.Response('{"ok":true}', 200);
      }
      if (req.method == 'POST' && req.url.path == '/api/v1/messages') {
        final body = jsonDecode(req.body) as Map<String, dynamic>;
        expect(body['ciphertext_hex'], '0102aa');
        return http.Response('', 201);
      }
      if (req.url.path.contains('/api/v1/messages/by-swarm/')) {
        return http.Response(
          jsonEncode([
            {'message_id': 'm1', 'ciphertext_hex': '0102aa'},
          ]),
          200,
        );
      }
      return http.Response('nope', 404);
    });

    final client = ChatSmokeClient(
      baseUrl: 'http://127.0.0.1:8443',
      httpClient: mock,
    );
    expect(await client.health(), isTrue);
    await client.sendCiphertext(
      messageId: 'm1',
      swarmId: 's1',
      ciphertext: cipher,
    );
    final got = await client.fetchCiphertexts('s1');
    expect(got.single, cipher);
  });
}
