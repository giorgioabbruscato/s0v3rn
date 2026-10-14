/// Parse / encode invite identifiers (FEAT-071).
///
/// Deep link scheme: `sovereign://u/<Sov_ID>`
/// Invite QR prefix: `sovid1:` (distinct from verifying-key `sovvk1:`).
///
/// Example:
/// ```dart
/// final id = InviteId.parse('sovereign://u/Sov_alice'); // Sov_alice
/// final link = InviteId.deepLink('Sov_alice');
/// ```
///
/// Errors: returns null for malformed input (UI maps to INVALID_ID).
///
/// Security: IDs are persistent identifiers — UI must warn; never log tokens.
class InviteId {
  InviteId._();

  static const deepLinkPrefix = 'sovereign://u/';
  static const qrPrefix = 'sovid1:';

  /// Accepts bare `Sov_…`, deep link, or invite QR payload.
  static String? parse(String raw) {
    final s = raw.trim();
    if (s.isEmpty) return null;
    if (s.startsWith(deepLinkPrefix)) {
      return _validateSov(s.substring(deepLinkPrefix.length));
    }
    if (s.startsWith(qrPrefix)) {
      return _validateSov(s.substring(qrPrefix.length));
    }
    return _validateSov(s);
  }

  static String? _validateSov(String id) {
    if (!id.startsWith('Sov_')) return null;
    if (id.length < 5 || id.length > 80) return null;
    if (!RegExp(r'^Sov_[A-Za-z0-9_-]+$').hasMatch(id)) return null;
    return id;
  }

  /// Deep link for sharing.
  static String deepLink(String publicId) {
    final id = _validateSov(publicId);
    if (id == null) {
      throw ArgumentError('invalid public id');
    }
    return '$deepLinkPrefix$id';
  }

  /// Invite QR payload (not safety-number / verifying-key QR).
  static String qrPayload(String publicId) {
    final id = _validateSov(publicId);
    if (id == null) {
      throw ArgumentError('invalid public id');
    }
    return '$qrPrefix$id';
  }
}
