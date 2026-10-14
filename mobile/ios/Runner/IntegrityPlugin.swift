import Flutter
import Foundation

/// TASK-099: MethodChannel `sovereign.integrity` — heuristic jailbreak signals.
///
/// Residual: heuristics are bypassable; not a substitute for PIN/AEAD.
/// Soft gap: DeviceCheck / commercial RASP not wired; simulator often reports ok.
final class IntegrityPlugin: NSObject, FlutterPlugin {
  static func register(with registrar: FlutterPluginRegistrar) {
    let channel = FlutterMethodChannel(
      name: "sovereign.integrity",
      binaryMessenger: registrar.messenger()
    )
    channel.setMethodCallHandler(IntegrityPlugin().handle)
  }

  private func handle(_ call: FlutterMethodCall, result: @escaping FlutterResult) {
    switch call.method {
    case "check":
      result(probe())
    default:
      result(FlutterMethodNotImplemented)
    }
  }

  private func probe() -> [String: String] {
    var hits: [String] = []
    let paths = [
      "/Applications/Cydia.app",
      "/Library/MobileSubstrate/MobileSubstrate.dylib",
      "/bin/bash",
      "/usr/sbin/sshd",
      "/etc/apt",
      "/private/var/lib/apt/",
      "/private/var/lib/cydia",
      "/private/var/mobile/Library/SBSettings/Themes",
    ]
    let fm = FileManager.default
    for path in paths {
      if fm.fileExists(atPath: path) {
        hits.append("jb_path")
        break
      }
    }
    // Write outside sandbox (classic check; expected to fail on stock iOS).
    let test = "/private/jailbreak_probe_\(UUID().uuidString)"
    do {
      try "x".write(toFile: test, atomically: true, encoding: .utf8)
      try? fm.removeItem(atPath: test)
      hits.append("sandbox_write")
    } catch {
      // Expected on non-jailbroken devices.
    }

    if !hits.isEmpty {
      return [
        "status": "compromised",
        "reason": "Jailbreak indicators present (\(hits.joined(separator: ",")))",
      ]
    }
    return ["status": "ok", "reason": ""]
  }
}
