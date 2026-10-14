import 'package:flutter/material.dart';

import 'media_models.dart';

/// Media message bubble / placeholder (FEAT-074).
///
/// Thumbnails are local-only after decrypt — never from server plaintext.
class MediaBubble extends StatelessWidget {
  const MediaBubble({
    super.key,
    required this.attachment,
    this.onOpen,
  });

  final MediaAttachment attachment;
  final VoidCallback? onOpen;

  @override
  Widget build(BuildContext context) {
    if (attachment.expired) {
      return Container(
        key: const Key('media-expired'),
        padding: const EdgeInsets.all(12),
        child: const Text('Media expired'),
      );
    }
    return InkWell(
      key: Key('media-bubble-${attachment.contentId}'),
      onTap: onOpen,
      child: Container(
        padding: const EdgeInsets.all(12),
        decoration: BoxDecoration(
          color: Theme.of(context).colorScheme.surfaceContainerHighest,
          borderRadius: BorderRadius.circular(8),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            const Icon(Icons.attach_file),
            const SizedBox(width: 8),
            Text('${attachment.tier.name} · ${attachment.byteLength} B'),
          ],
        ),
      ),
    );
  }
}
