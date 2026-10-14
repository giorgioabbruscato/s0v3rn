import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';

/// Obscures sensitive Flutter UI when the app is inactive / backgrounded
/// (TASK-092). Complements Android [FLAG_SECURE] and iOS native privacy covers.
///
/// Example:
/// ```dart
/// ScreenPrivacyGuard(child: GatedHome(...))
/// ```
///
/// Security: blank overlay only — not DRM against physical cameras. Never log
/// PIN/chat content from this widget.
class ScreenPrivacyGuard extends StatefulWidget {
  const ScreenPrivacyGuard({
    super.key,
    required this.child,
    this.enabled = true,
  });

  final Widget child;

  /// When false (narrow tests), never show the privacy overlay.
  final bool enabled;

  @override
  State<ScreenPrivacyGuard> createState() => _ScreenPrivacyGuardState();
}

class _ScreenPrivacyGuardState extends State<ScreenPrivacyGuard>
    with WidgetsBindingObserver {
  bool _obscure = false;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    _sync(SchedulerBinding.instance.lifecycleState);
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    _sync(state);
  }

  void _sync(AppLifecycleState? state) {
    if (!widget.enabled) return;
    final hide = state == AppLifecycleState.inactive ||
        state == AppLifecycleState.paused ||
        state == AppLifecycleState.hidden ||
        state == AppLifecycleState.detached;
    if (hide != _obscure && mounted) {
      setState(() => _obscure = hide);
    } else {
      _obscure = hide;
    }
  }

  @override
  Widget build(BuildContext context) {
    return Stack(
      fit: StackFit.expand,
      children: [
        widget.child,
        if (_obscure && widget.enabled)
          const ColoredBox(
            key: Key('screen-privacy-overlay'),
            color: Color(0xFF0B1F1A),
            child: SizedBox.expand(),
          ),
      ],
    );
  }
}
