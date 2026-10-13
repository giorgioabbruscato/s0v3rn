import 'dart:typed_data';

/// Verification traffic-light status shown to the user.
enum VerificationStatus {
  /// Peer not yet compared (or incomplete data).
  pending,

  /// Local and peer safety numbers match.
  verified,

  /// Local and peer safety numbers disagree.
  mismatch,
}

/// UI-facing safety number (produced by Rust/FFI in production).
class SafetyNumberData {
  const SafetyNumberData({
    required this.emoji,
    required this.digits,
  });

  /// Exactly six emoji strings.
  final List<String> emoji;

  /// Exactly four ASCII digits.
  final String digits;

  String get display => '${emoji.join()}$digits';

  bool get isWellFormed =>
      emoji.length == 6 &&
      digits.length == 4 &&
      digits.split('').every((c) => c.codeUnitAt(0) >= 48 && c.codeUnitAt(0) <= 57);
}

/// Abstraction over Rust safety-number generation (no Dart crypto).
abstract class VerificationBridge {
  SafetyNumberData safetyNumber(Uint8List localVk, Uint8List peerVk);
}

/// Deterministic fixture bridge for UI tests and demos (not production crypto).
///
/// Returns the same safety number for any valid 32-byte pair (order-independent
/// display). Production must call Rust `SafetyNumber` via FFI.
class FixtureVerificationBridge implements VerificationBridge {
  @override
  SafetyNumberData safetyNumber(Uint8List localVk, Uint8List peerVk) {
    assert(localVk.length == 32 && peerVk.length == 32);
    return const SafetyNumberData(
      emoji: ['😀', '🔒', '🦊', '🌙', '⚡', '🎯'],
      digits: '4242',
    );
  }
}

/// Test-only bridge that returns different digits depending on key order
/// (forces a mismatch UI path).
class MismatchVerificationBridge implements VerificationBridge {
  @override
  SafetyNumberData safetyNumber(Uint8List localVk, Uint8List peerVk) {
    final digits = localVk[0] <= peerVk[0] ? '1111' : '9999';
    return SafetyNumberData(
      emoji: const ['😀', '🔒', '🦊', '🌙', '⚡', '🎯'],
      digits: digits,
    );
  }
}
