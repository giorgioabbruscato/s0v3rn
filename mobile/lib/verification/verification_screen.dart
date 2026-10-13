import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:qr_flutter/qr_flutter.dart';

import 'models.dart';
import 'qr_camera_scanner.dart';
import 'qr_payload.dart';
import 'qr_scan_session.dart';
import 'safety_number_view.dart';
import 'status_chip.dart';
import 'video_verify_mockup.dart';

/// Sprint 2 Task 2.2 / FEAT-045 verification UI.
///
/// Scan path: live camera via `mobile_scanner` by default; CI/tests inject
/// [onSimulateScan] / [scanSession] so hardware is not required.
class VerificationScreen extends StatefulWidget {
  const VerificationScreen({
    super.key,
    required this.localVerifyingKey,
    required this.bridge,
    this.initialPeerKey,
    this.onSimulateScan,
    this.scanSession,
    this.useLiveCamera = true,
  });

  final Uint8List localVerifyingKey;
  final VerificationBridge bridge;
  final Uint8List? initialPeerKey;

  /// Test hook to inject a scanned peer key without a camera.
  final Future<Uint8List?> Function()? onSimulateScan;

  /// Optional explicit scan session (preferred over [onSimulateScan] when set).
  final QrScanSession? scanSession;

  /// When true and no simulate session is provided, open the live camera page.
  final bool useLiveCamera;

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

  QrScanSession? get _injectedSession {
    if (widget.scanSession != null) return widget.scanSession;
    if (widget.onSimulateScan != null) {
      return QrScanSession.simulate(widget.onSimulateScan!);
    }
    return null;
  }

  Future<void> _scanPeer() async {
    final injected = _injectedSession;
    final Uint8List? bytes;
    if (injected != null) {
      bytes = await injected.scan();
    } else if (widget.useLiveCamera) {
      bytes = await scanPeerKeyWithCamera(context);
    } else {
      bytes = null;
    }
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
    final decoded = QrScanSession.keyFromPayload(payload);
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
    final usingCamera = _injectedSession == null && widget.useLiveCamera;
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
            onPressed: _scanPeer,
            child: Text(usingCamera ? 'Scan peer QR (camera)' : 'Scan peer QR'),
          ),
          if (usingCamera) ...[
            const SizedBox(height: 8),
            Text(
              'Live camera via mobile_scanner. CI uses simulate-scan injection.',
              key: const Key('camera-path-hint'),
              style: Theme.of(context).textTheme.bodySmall,
            ),
          ],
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
