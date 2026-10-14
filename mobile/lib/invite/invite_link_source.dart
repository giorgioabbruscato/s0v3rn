import 'dart:async';

import 'package:app_links/app_links.dart';
import 'package:flutter/foundation.dart';

/// Platform source for cold-start + warm invite URIs (TASK-098).
abstract class InviteLinkSource {
  Future<Uri?> getInitialLink();

  Stream<Uri> get uriLinkStream;
}

/// Production source via `app_links` (Android App Links / iOS Universal Links
/// + secondary `sovereign://`).
class AppLinksInviteSource implements InviteLinkSource {
  AppLinksInviteSource({AppLinks? appLinks}) : _appLinks = appLinks ?? AppLinks();

  final AppLinks _appLinks;

  @override
  Future<Uri?> getInitialLink() async {
    try {
      return await _appLinks.getInitialLink();
    } on Object catch (e, st) {
      debugPrint('InviteLinkSource initial link unavailable: $e');
      assert(() {
        debugPrint('$st');
        return true;
      }());
      return null;
    }
  }

  @override
  Stream<Uri> get uriLinkStream => _appLinks.uriLinkStream;
}

/// Test fake — set [initial] and/or call [emit].
class FakeInviteLinkSource implements InviteLinkSource {
  FakeInviteLinkSource({this.initial});

  Uri? initial;
  final _controller = StreamController<Uri>.broadcast();

  void emit(Uri uri) => _controller.add(uri);

  void dispose() => _controller.close();

  @override
  Future<Uri?> getInitialLink() async => initial;

  @override
  Stream<Uri> get uriLinkStream => _controller.stream;
}
