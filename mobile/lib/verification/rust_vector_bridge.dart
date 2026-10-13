import 'dart:convert';
import 'dart:typed_data';

import 'models.dart';

/// Safety-number bridge backed by golden vectors from `sovereign-crypto` (FEAT-013).
///
/// Production apps should call Rust FFI; this bridge proves Flutter UI matches
/// Rust output for the shared alice-bob fixture without Dart cryptography.
class RustVectorVerificationBridge implements VerificationBridge {
  RustVectorVerificationBridge(this.vector);

  final SafetyVector vector;

  factory RustVectorVerificationBridge.fromJsonString(String json) {
    return RustVectorVerificationBridge(SafetyVector.fromJson(jsonDecode(json) as Map<String, dynamic>));
  }

  @override
  SafetyNumberData safetyNumber(Uint8List localVk, Uint8List peerVk) {
    final matchesForward = _eq(localVk, vector.localVk) && _eq(peerVk, vector.peerVk);
    final matchesReverse = _eq(localVk, vector.peerVk) && _eq(peerVk, vector.localVk);
    if (!matchesForward && !matchesReverse) {
      throw StateError('keys do not match golden vector pair ${vector.pairId}');
    }
    return SafetyNumberData(emoji: vector.emoji, digits: vector.digits);
  }
}

class SafetyVector {
  SafetyVector({
    required this.pairId,
    required this.localVk,
    required this.peerVk,
    required this.emoji,
    required this.digits,
  });

  final String pairId;
  final Uint8List localVk;
  final Uint8List peerVk;
  final List<String> emoji;
  final String digits;

  factory SafetyVector.fromJson(Map<String, dynamic> json) {
    return SafetyVector(
      pairId: json['pair_id'] as String,
      localVk: _b64urlDecode(json['local_vk_b64'] as String),
      peerVk: _b64urlDecode(json['peer_vk_b64'] as String),
      emoji: (json['emoji'] as List<dynamic>).cast<String>(),
      digits: json['digits'] as String,
    );
  }
}

Uint8List _b64urlDecode(String input) {
  var s = input.replaceAll('-', '+').replaceAll('_', '/');
  switch (s.length % 4) {
    case 2:
      s += '==';
      break;
    case 3:
      s += '=';
      break;
  }
  return Uint8List.fromList(base64Decode(s));
}

bool _eq(Uint8List a, Uint8List b) {
  if (a.length != b.length) return false;
  for (var i = 0; i < a.length; i++) {
    if (a[i] != b[i]) return false;
  }
  return true;
}
