import 'package:flutter/material.dart';

import 'models.dart';

/// 🟢🟡🔴 verification status indicator.
class StatusChip extends StatelessWidget {
  const StatusChip({super.key, required this.status});

  final VerificationStatus status;

  @override
  Widget build(BuildContext context) {
    final (label, color, emoji) = switch (status) {
      VerificationStatus.verified => ('Verified', Colors.green, '🟢'),
      VerificationStatus.pending => ('Pending', Colors.amber, '🟡'),
      VerificationStatus.mismatch => ('Mismatch', Colors.red, '🔴'),
    };
    return Chip(
      key: Key('status-${status.name}'),
      avatar: Text(emoji, style: const TextStyle(fontSize: 16)),
      label: Text(label),
      backgroundColor: color.withValues(alpha: 0.2),
    );
  }
}
