import 'package:flutter/material.dart';

/// Placeholder encrypted video verification screen (no WebRTC yet).
class VideoVerifyMockupScreen extends StatelessWidget {
  const VideoVerifyMockupScreen({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Video verify (mockup)')),
      body: const Center(
        child: Padding(
          padding: EdgeInsets.all(24),
          child: Text(
            key: Key('video-mockup-body'),
            'Encrypted video call verification will appear here. '
            'Compare safety numbers live on both devices. No media leaves the device in this mockup.',
            textAlign: TextAlign.center,
          ),
        ),
      ),
    );
  }
}
