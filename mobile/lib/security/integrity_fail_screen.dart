import 'package:flutter/material.dart';

import 'device_integrity.dart';

/// Clear blocked UX when jailbreak/root/tamper is detected (FEAT-060).
class IntegrityFailScreen extends StatelessWidget {
  const IntegrityFailScreen({
    super.key,
    required this.verdict,
    this.onRetry,
  });

  final IntegrityVerdict verdict;
  final VoidCallback? onRetry;

  @override
  Widget build(BuildContext context) {
    final reason = verdict.reason.isEmpty
        ? 'This device failed the local integrity check.'
        : verdict.reason;
    return Scaffold(
      key: const Key('integrity-fail-screen'),
      body: SafeArea(
        child: Padding(
          padding: const EdgeInsets.all(24),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              const SizedBox(height: 32),
              Icon(
                Icons.gpp_bad_outlined,
                size: 56,
                color: Theme.of(context).colorScheme.error,
              ),
              const SizedBox(height: 16),
              Text(
                'Device not trusted',
                key: const Key('integrity-fail-title'),
                style: Theme.of(context).textTheme.headlineSmall,
                textAlign: TextAlign.center,
              ),
              const SizedBox(height: 12),
              Text(
                reason,
                key: const Key('integrity-fail-reason'),
                textAlign: TextAlign.center,
              ),
              const SizedBox(height: 12),
              const Text(
                'SovereignChat blocks unlock on jailbroken or rooted devices '
                'to protect sealed identity material. Use an unmodified device, '
                'or restore from a recovery phrase on a clean install.',
                textAlign: TextAlign.center,
              ),
              const Spacer(),
              if (onRetry != null)
                OutlinedButton(
                  key: const Key('integrity-fail-retry'),
                  onPressed: onRetry,
                  child: const Text('Check again'),
                ),
            ],
          ),
        ),
      ),
    );
  }
}
