import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:mobile_scanner/mobile_scanner.dart';

import 'qr_scan_session.dart';

/// Full-screen live camera QR scanner for peer verifying keys (FEAT-045).
///
/// Pops with `Uint8List?` — 32-byte verifying key on success, `null` on cancel.
/// Does not perform cryptography; only decodes `sovvk1:` public payloads.
///
/// Example: push this route from [VerificationScreen] when the user taps Scan.
///
/// Errors: unrecognized payloads show a snackbar and keep scanning; cancel
/// returns `null`.
///
/// Security: camera frames are not logged; only public QR strings are decoded.
class QrCameraScannerPage extends StatefulWidget {
  const QrCameraScannerPage({super.key});

  @override
  State<QrCameraScannerPage> createState() => _QrCameraScannerPageState();
}

class _QrCameraScannerPageState extends State<QrCameraScannerPage> {
  final MobileScannerController _controller = MobileScannerController(
    detectionSpeed: DetectionSpeed.normal,
    facing: CameraFacing.back,
  );
  final Stopwatch _openWatch = Stopwatch();
  bool _handled = false;

  /// Last successful live-scan decode latency (FEAT-066 device lab; no PII).
  ///
  /// Cleared on each page open. Operators record milliseconds only.
  static Duration? lastDecodeLatency;

  @override
  void initState() {
    super.initState();
    lastDecodeLatency = null;
    _openWatch.start();
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  void _onDetect(BarcodeCapture capture) {
    if (_handled) return;
    for (final barcode in capture.barcodes) {
      final raw = barcode.rawValue;
      if (raw == null || raw.isEmpty) continue;
      final key = QrScanSession.keyFromPayload(raw);
      if (key == null) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Unrecognized QR payload.')),
        );
        continue;
      }
      _handled = true;
      _openWatch.stop();
      lastDecodeLatency = _openWatch.elapsed;
      Navigator.of(context).pop<Uint8List>(key);
      return;
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('Scan peer QR'),
        actions: [
          IconButton(
            key: const Key('btn-cancel-camera-scan'),
            tooltip: 'Cancel',
            onPressed: () => Navigator.of(context).pop<Uint8List?>(null),
            icon: const Icon(Icons.close),
          ),
        ],
      ),
      body: Stack(
        fit: StackFit.expand,
        children: [
          MobileScanner(
            key: const Key('mobile-scanner'),
            controller: _controller,
            onDetect: _onDetect,
          ),
          const Align(
            alignment: Alignment.bottomCenter,
            child: Padding(
              padding: EdgeInsets.all(24),
              child: Text(
                'Point at a SovereignChat verifying-key QR. No PII is stored.',
                textAlign: TextAlign.center,
                style: TextStyle(color: Colors.white, shadows: [
                  Shadow(blurRadius: 4, color: Colors.black),
                ]),
              ),
            ),
          ),
        ],
      ),
    );
  }
}

/// Opens [QrCameraScannerPage] and returns the scanned verifying key, if any.
Future<Uint8List?> scanPeerKeyWithCamera(BuildContext context) {
  return Navigator.of(context).push<Uint8List>(
    MaterialPageRoute<Uint8List>(
      builder: (_) => const QrCameraScannerPage(),
    ),
  );
}
