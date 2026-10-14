import 'dart:async';

import 'package:flutter/material.dart';

import 'deep_link_router.dart';
import 'invite_link_source.dart';

/// Captures OS invite URIs into [DeepLinkRouter] (TASK-098).
///
/// Does **not** add contacts — only stores pending peer id for unlock-then-confirm.
///
/// Example:
/// ```dart
/// InviteLinkListener(child: GatedHome(...))
/// ```
///
/// Security: never logs full URIs; invalid links ignored.
class InviteLinkListener extends StatefulWidget {
  const InviteLinkListener({
    super.key,
    required this.child,
    this.source,
    this.enabled = true,
  });

  final Widget child;

  /// Defaults to [AppLinksInviteSource] when null.
  final InviteLinkSource? source;

  /// When false (narrow tests), skip platform link subscription.
  final bool enabled;

  @override
  State<InviteLinkListener> createState() => _InviteLinkListenerState();
}

class _InviteLinkListenerState extends State<InviteLinkListener> {
  StreamSubscription<Uri>? _sub;
  InviteLinkSource? _owned;

  @override
  void initState() {
    super.initState();
    if (!widget.enabled) return;
    final source = widget.source ?? AppLinksInviteSource();
    if (widget.source == null) _owned = source;
    unawaited(_bootstrap(source));
    _sub = source.uriLinkStream.listen(_onUri);
  }

  Future<void> _bootstrap(InviteLinkSource source) async {
    final initial = await source.getInitialLink();
    if (initial != null) _onUri(initial);
  }

  void _onUri(Uri uri) {
    DeepLinkRouter.capture(uri.toString());
  }

  @override
  void dispose() {
    unawaited(_sub?.cancel() ?? Future<void>.value());
    final owned = _owned;
    if (owned is FakeInviteLinkSource) {
      owned.dispose();
    }
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => widget.child;
}
