import 'package:flutter/material.dart';

import 'models.dart';

/// Large emoji row + checksum for small screens.
class SafetyNumberView extends StatelessWidget {
  const SafetyNumberView({super.key, required this.data});

  final SafetyNumberData data;

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        Wrap(
          alignment: WrapAlignment.center,
          spacing: 8,
          runSpacing: 8,
          children: [
            for (var i = 0; i < data.emoji.length; i++)
              Text(
                data.emoji[i],
                key: Key('safety-emoji-$i'),
                style: const TextStyle(fontSize: 40),
              ),
          ],
        ),
        const SizedBox(height: 12),
        Text(
          data.digits,
          key: const Key('safety-digits'),
          style: Theme.of(context).textTheme.headlineMedium?.copyWith(
                letterSpacing: 4,
                fontWeight: FontWeight.w600,
              ),
        ),
      ],
    );
  }
}
