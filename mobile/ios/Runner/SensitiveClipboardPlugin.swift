import Flutter
import UIKit
import UniformTypeIdentifiers

/// TASK-096: MethodChannel `sovereign.clipboard` — expire / clear pasteboard.
final class SensitiveClipboardPlugin: NSObject, FlutterPlugin {
  static func register(with registrar: FlutterPluginRegistrar) {
    let channel = FlutterMethodChannel(
      name: "sovereign.clipboard",
      binaryMessenger: registrar.messenger()
    )
    let instance = SensitiveClipboardPlugin()
    channel.setMethodCallHandler(instance.handle)
  }

  private func handle(_ call: FlutterMethodCall, result: @escaping FlutterResult) {
    switch call.method {
    case "setSensitive":
      guard
        let args = call.arguments as? [String: Any],
        let text = args["text"] as? String
      else {
        result(
          FlutterError(code: "INVALID_ARG", message: "text required", details: nil)
        )
        return
      }
      let seconds = max(1, min((args["expireSeconds"] as? Int) ?? 60, 300))
      setSensitive(text: text, expireSeconds: TimeInterval(seconds))
      result(nil)
    case "clear":
      UIPasteboard.general.items = []
      result(nil)
    default:
      result(FlutterMethodNotImplemented)
    }
  }

  private func setSensitive(text: String, expireSeconds: TimeInterval) {
    let pb = UIPasteboard.general
    let expiration = Date().addingTimeInterval(expireSeconds)
    if #available(iOS 14.0, *) {
      pb.setItems(
        [[UTType.utf8PlainText.identifier: text]],
        options: [
          .expirationDate: expiration,
          .localOnly: true,
        ]
      )
    } else {
      pb.string = text
      // Pre-14: Dart-side timer clears via `clear`.
    }
  }
}
