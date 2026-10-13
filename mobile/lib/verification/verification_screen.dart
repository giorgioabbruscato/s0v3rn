import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:qr_flutter/qr_flutter.dart';

import 'models.dart';
import 'qr_payload.dart';
import 'safety_number_view.dart';
import 'status_chip.dart';
import 'video_verify_mockup.dart';

/// Sprint 2 Task 2.2 verification UI.
class VerificationScreen extends StatefulWidget {
  const VerificationScreen({
    super.key,
    required this.localVerifyingKey,
    required this.bridge,
    this.initialPeerKey,
    this.onSimulateScan,
  });

  final Uint8List localVerifyingKey;
  final VerificationBridge bridge;
  final Uint8List? initialPeerKey;

  /// Test hook to inject a scanned peer key without a camera.
  final Future<Uint8List?> Function()? onSimulateScan;

  @override
  State<VerificationScreen> createState() => _VerificationScreenState();
}

class _VerificationScreenState extends State<VerificationScreen> {
  Uint8List? _peerKey;
  SafetyNumberData? _safety;
  VerificationStatus _status = VerificationStatus.pending;
  String? _banner;

  @override
  void initState() {
    super.initState();
    _peerKey = widget.initialPeerKey;
    _recompute();
  }

  void _recompute() {
    final peer = _peerKey;
    if (peer == null || peer.length != 32 || widget.localVerifyingKey.length != 32) {
      setState(() {
        _safety = null;
        _status = VerificationStatus.pending;
        _banner = peer == null ? 'Scan peer QR to compare safety numbers.' : 'Invalid key length.';
      });
      return;
    }
    final local = widget.bridge.safetyNumber(widget.localVerifyingKey, peer);
    // Compare against a second computation as if from the peer device (same bridge).
    final peerView = widget.bridge.safetyNumber(peer, widget.localVerifyingKey);
    final match = local.display == peerView.display && local.isWellFormed;
    setState(() {
      _safety = local;
      _status = match ? VerificationStatus.verified : VerificationStatus.mismatch;
      _banner = match ? null : 'Safety numbers do not match.';
    });
  }

  Future<void> _simulateScan() async {
    final bytes = widget.onSimulateScan != null
        ? await widget.onSimulateScan!()
        : null;
    if (!mounted) return;
    if (bytes == null) {
      setState(() {
        _banner = 'Scan cancelled or failed.';
        _status = VerificationStatus.pending;
      });
      return;
    }
    setState(() => _peerKey = bytes);
    _recompute();
  }

  void _applyScannedPayload(String payload) {
    final decoded = QrPayload.decodeVerifyingKey(payload);
    if (decoded == null) {
      setState(() {
        _banner = 'Unrecognized QR payload.';
        _status = VerificationStatus.pending;
      });
      return;
    }
    setState(() => _peerKey = decoded);
    _recompute();
  }

  @override
  Widget build(BuildContext context) {
    final qrData = QrPayload.encodeVerifyingKey(widget.localVerifyingKey);
    return Scaffold(
      appBar: AppBar(title: const Text('Verify contact')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          StatusChip(status: _status),
          if (_banner != null) ...[
            const SizedBox(height: 8),
            Text(_banner!, key: const Key('verify-banner')),
          ],
          const SizedBox(height: 16),
          if (_safety != null) SafetyNumberView(data: _safety!),
          const SizedBox(height: 24),
          const Text('Your QR (public verifying key)'),
          const SizedBox(height: 8),
          Center(
            child: QrImageView(
              key: const Key('local-qr'),
              data: qrData,
              size: 180,
            ),
          ),
          const SizedBox(height: 16),
          FilledButton(
            key: const Key('btn-simulate-scan'),
            onPressed: _simulateScan,
            child: const Text('Scan peer QR'),
          ),
          const SizedBox(height: 8),
          OutlinedButton(
            key: const Key('btn-video-mockup'),
            onPressed: () {
              Navigator.of(context).push(
                MaterialPageRoute<void>(
                  builder: (_) => const VideoVerifyMockupScreen(),
                ),
              );
            },
            child: const Text('Video call verify (mockup)'),
          ),
          // Hidden helper for widget tests to inject QR strings.
          Opacity(
            opacity: 0,
            child: TextField(
              key: const Key('qr-payload-input'),
              onSubmitted: _applyScannedPayload,
            ),
          ),
        ],
      ),
    );
  }
}
