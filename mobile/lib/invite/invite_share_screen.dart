import 'package:flutter/material.dart';
import 'package:qr_flutter/qr_flutter.dart';

import '../security/sensitive_clipboard.dart';
import 'invite_id.dart';

/// Share local `Sov_` ID via copy, deep link, or invite QR (FEAT-071).
///
/// Example: `InviteShareScreen(localPublicId: 'Sov_…')`
///
/// Security: warns that IDs are persistent identifiers; no phone book.
class InviteShareScreen extends StatelessWidget {
  const InviteShareScreen({
    super.key,
    required this.localPublicId,
  });

  final String localPublicId;

  @override
  Widget build(BuildContext context) {
    // Primary: verified HTTPS App / Universal Link (TASK-098).
    final link = InviteId.httpsInviteLink(localPublicId);
    final qr = InviteId.qrPayload(localPublicId);
    return Scaffold(
      key: const Key('invite-share'),
      appBar: AppBar(title: const Text('Invite')),
      body: ListView(
        padding: const EdgeInsets.all(24),
        children: [
          const Text(
            'Share your SovereignChat ID. This is a persistent identifier — '
            'anyone with it can start a chat request. No phone book is used.',
          ),
          const SizedBox(height: 16),
          SelectableText(
            localPublicId,
            style: const TextStyle(fontSize: 18, fontWeight: FontWeight.w600),
          ),
          const SizedBox(height: 8),
          FilledButton.tonalIcon(
            key: const Key('invite-copy-id'),
            onPressed: () async {
              await SensitiveClipboard.instance.copy(
                kind: SensitiveClipboardKind.publicId,
                text: localPublicId,
              );
              if (context.mounted) {
                ScaffoldMessenger.of(context).showSnackBar(
                  const SnackBar(content: Text(SensitiveClipboard.warningMessage)),
                );
              }
            },
            icon: const Icon(Icons.copy),
            label: const Text('Copy ID'),
          ),
          const SizedBox(height: 8),
          OutlinedButton.icon(
            key: const Key('invite-copy-link'),
            onPressed: () async {
              await SensitiveClipboard.instance.copy(
                kind: SensitiveClipboardKind.inviteLink,
                text: link,
              );
              if (context.mounted) {
                ScaffoldMessenger.of(context).showSnackBar(
                  const SnackBar(content: Text(SensitiveClipboard.warningMessage)),
                );
              }
            },
            icon: const Icon(Icons.link),
            label: const Text('Copy invite link'),
          ),
          const SizedBox(height: 8),
          Text(
            'Link uses https://${InviteId.inviteHost}/u/… (App Links). '
            'Custom sovereign:// is secondary and spoofable.',
            style: Theme.of(context).textTheme.bodySmall,
          ),
          const SizedBox(height: 24),
          Center(
            child: QrImageView(
              key: const Key('invite-qr'),
              data: qr,
              size: 200,
            ),
          ),
          const SizedBox(height: 8),
          const Text(
            'QR encodes an invite ID (sovid1:), not a safety-number verify code.',
            textAlign: TextAlign.center,
          ),
        ],
      ),
    );
  }
}
