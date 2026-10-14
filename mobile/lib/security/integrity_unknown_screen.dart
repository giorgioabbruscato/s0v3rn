import 'package:flutter/material.dart';

import 'device_integrity.dart';

/// Soft-warn when integrity probe is [IntegrityStatus.unknown] under
/// [IntegrityPolicy.standard] (TASK-099). User must acknowledge — not a silent open.
///
/// Security: acknowledgment is UX only; PIN/AEAD remain the real control.
/// High-risk policy blocks instead of showing this screen.
class IntegrityUnknownScreen extends StatelessWidget {
  const IntegrityUnknownScreen({
    super.key,
    required this.verdict,
    required this.onAcknowledge,
  });

  final IntegrityVerdict verdict;
  final VoidCallback onAcknowledge;

  @override
  Widget build(BuildContext context) {
    final reason = verdict.reason.isEmpty
        ? 'Device integrity could not be verified.'
        : verdict.reason;
    return Scaffold(
      key: const Key('integrity-unknown-screen'),
      body: SafeArea(
        child: Padding(
          padding: const EdgeInsets.all(24),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              const SizedBox(height: 32),
              Icon(
                Icons.warning_amber_outlined,
                size: 56,
                color: Theme.of(context).colorScheme.tertiary,
              ),
              const SizedBox(height: 16),
              Text(
                'Integrity check incomplete',
                key: const Key('integrity-unknown-title'),
                style: Theme.of(context).textTheme.headlineSmall,
                textAlign: TextAlign.center,
              ),
              const SizedBox(height: 12),
              Text(
                reason,
                key: const Key('integrity-unknown-reason'),
                textAlign: TextAlign.center,
              ),
              const SizedBox(height: 12),
              const Text(
                'Local jailbreak/root detection did not return a clear result. '
                'This is a secondary control — your PIN still unlocks sealed '
                'identity via Rust AEAD. Continue only if you trust this device.',
                textAlign: TextAlign.center,
              ),
              const Spacer(),
              FilledButton(
                key: const Key('integrity-unknown-ack'),
                onPressed: onAcknowledge,
                child: const Text('I understand — continue'),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
