import Flutter
import Foundation

/// Registers `sovereign.identity` / `sovereign.message` MethodChannels.
///
/// Soft gap (this host): full Xcode is required to link `libsovereign_mobile_ffi.a`
/// from `scripts/build_mobile_ffi.sh --ios`. Until the staticlib is linked in CI,
/// handlers return `NATIVE_MISSING` (fail-closed — never fixture AEAD).
///
/// CI path: `.github/workflows/mobile-ffi.yml` builds the staticlib and a follow-up
/// PR wires C ABI via bridging header (same symbols as Android JNI wrappers).
final class SovereignCryptoPlugin: NSObject, FlutterPlugin {
  static func register(with registrar: FlutterPluginRegistrar) {
    let instance = SovereignCryptoPlugin()
    let identity = FlutterMethodChannel(
      name: "sovereign.identity",
      binaryMessenger: registrar.messenger()
    )
    let message = FlutterMethodChannel(
      name: "sovereign.message",
      binaryMessenger: registrar.messenger()
    )
    identity.setMethodCallHandler(instance.handle)
    message.setMethodCallHandler(instance.handle)
  }

  private func handle(_ call: FlutterMethodCall, result: @escaping FlutterResult) {
    // Fail closed until CI packages + links libsovereign_mobile_ffi.a (TASK-087 soft gap).
    result(
      FlutterError(
        code: "NATIVE_MISSING",
        message:
          "iOS staticlib not linked — build with scripts/build_mobile_ffi.sh --ios on Xcode host / CI",
        details: nil
      )
    )
  }
}
