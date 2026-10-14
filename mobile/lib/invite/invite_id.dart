/// Parse / encode invite identifiers (FEAT-071 / TASK-098).
///
/// Primary share link (verified App / Universal Links):
/// `https://invite.sovereign.chat/u/<Sov_ID>`
///
/// Secondary custom scheme (spoofable by design — confirm-after-unlock required):
/// `sovereign://u/<Sov_ID>`
///
/// Invite QR prefix: `sovid1:` (distinct from verifying-key `sovvk1:`).
///
/// Example:
/// ```dart
/// final id = InviteId.parse('https://invite.sovereign.chat/u/Sov_alice');
/// final https = InviteId.httpsInviteLink('Sov_alice');
/// final custom = InviteId.deepLink('Sov_alice'); // secondary
/// ```
///
/// Errors: returns null for malformed input (UI maps to INVALID_ID).
///
/// Security: IDs are persistent identifiers — UI must warn; never log tokens.
class InviteId {
  InviteId._();

  /// Canonical HTTPS host for verified invite App Links / Universal Links.
  static const inviteHost = 'invite.sovereign.chat';

  static const httpsInvitePrefix = 'https://$inviteHost/u/';
  static const deepLinkPrefix = 'sovereign://u/';
  static const qrPrefix = 'sovid1:';

  /// Accepts bare `Sov_…`, HTTPS invite, custom scheme, or invite QR payload.
  static String? parse(String raw) {
    final s = raw.trim();
    if (s.isEmpty) return null;

    final uri = Uri.tryParse(s);
    if (uri != null && uri.hasScheme) {
      final fromUri = _fromUri(uri);
      if (fromUri != null) return fromUri;
    }

    if (s.startsWith(httpsInvitePrefix)) {
      return _validateSov(s.substring(httpsInvitePrefix.length));
    }
    if (s.startsWith(deepLinkPrefix)) {
      return _validateSov(s.substring(deepLinkPrefix.length));
    }
    if (s.startsWith(qrPrefix)) {
      return _validateSov(s.substring(qrPrefix.length));
    }
    return _validateSov(s);
  }

  static String? _fromUri(Uri uri) {
    final host = uri.host.toLowerCase();
    final segments = uri.pathSegments.where((p) => p.isNotEmpty).toList();

    // https://invite.sovereign.chat/u/Sov_…
    if ((uri.scheme == 'https' || uri.scheme == 'http') &&
        host == inviteHost &&
        segments.length >= 2 &&
        segments[0] == 'u') {
      return _validateSov(segments[1]);
    }

    // sovereign://u/Sov_…  (host == "u", path /Sov_… or pathSegments)
    if (uri.scheme == 'sovereign' && host == 'u') {
      if (segments.isNotEmpty) return _validateSov(segments.first);
      final id = uri.path.startsWith('/') ? uri.path.substring(1) : uri.path;
      return _validateSov(id);
    }

    return null;
  }

  static String? _validateSov(String id) {
    // Strip query/fragment if pasted from a messy URL fragment.
    final clean = id.split('?').first.split('#').first.trim();
    if (!clean.startsWith('Sov_')) return null;
    if (clean.length < 5 || clean.length > 80) return null;
    if (!RegExp(r'^Sov_[A-Za-z0-9_-]+$').hasMatch(clean)) return null;
    return clean;
  }

  /// Primary HTTPS invite link for sharing (App Links / Universal Links).
  static String httpsInviteLink(String publicId) {
    final id = _validateSov(publicId);
    if (id == null) {
      throw ArgumentError('invalid public id');
    }
    return '$httpsInvitePrefix$id';
  }

  /// Secondary custom-scheme deep link (spoofable — never trust alone).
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
