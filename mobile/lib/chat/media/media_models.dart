/// In-chat media reference (FEAT-074). Ciphertext / content id only on wire.
enum MediaTier { small, medium, large }

/// Local media attachment metadata after pick (before/after encrypt).
class MediaAttachment {
  const MediaAttachment({
    required this.contentId,
    required this.tier,
    required this.byteLength,
    this.mimeType = 'application/octet-stream',
    this.expired = false,
  });

  final String contentId;
  final MediaTier tier;
  final int byteLength;
  final String mimeType;
  final bool expired;
}

/// Soft limits aligned with file FEATs (illustrative Wave A).
class MediaLimits {
  static const maxSmallBytes = 256 * 1024;
  static const maxMediumBytes = 10 * 1024 * 1024;
  static const maxLargeBytes = 50 * 1024 * 1024;

  /// Reject oversize before upload.
  static String? rejectReason(int byteLength) {
    if (byteLength <= 0) return 'Empty file';
    if (byteLength > maxLargeBytes) return 'File too large';
    return null;
  }

  static MediaTier tierFor(int byteLength) {
    if (byteLength <= maxSmallBytes) return MediaTier.small;
    if (byteLength <= maxMediumBytes) return MediaTier.medium;
    return MediaTier.large;
  }
}
