import Flutter
import UIKit

@main
@objc class AppDelegate: FlutterAppDelegate, FlutterImplicitEngineDelegate {
  /// Blank cover for app-switcher / resign-active (TASK-092). SceneDelegate
  /// also installs a cover when using UIScene lifecycle.
  private var privacyCover: UIView?

  override func application(
    _ application: UIApplication,
    didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]?
  ) -> Bool {
    return super.application(application, didFinishLaunchingWithOptions: launchOptions)
  }

  func didInitializeImplicitFlutterEngine(_ engineBridge: FlutterImplicitEngineBridge) {
    GeneratedPluginRegistrant.register(with: engineBridge.pluginRegistry)
    if let registrar = engineBridge.pluginRegistry.registrar(forPlugin: "SovereignCryptoPlugin") {
      SovereignCryptoPlugin.register(with: registrar)
    }
    if let registrar = engineBridge.pluginRegistry.registrar(forPlugin: "SensitiveClipboardPlugin") {
      SensitiveClipboardPlugin.register(with: registrar)
    }
    if let registrar = engineBridge.pluginRegistry.registrar(forPlugin: "IntegrityPlugin") {
      IntegrityPlugin.register(with: registrar)
    }
  }

  override func applicationWillResignActive(_ application: UIApplication) {
    showPrivacyCover()
    super.applicationWillResignActive(application)
  }

  override func applicationDidBecomeActive(_ application: UIApplication) {
    hidePrivacyCover()
    super.applicationDidBecomeActive(application)
  }

  override func applicationDidEnterBackground(_ application: UIApplication) {
    showPrivacyCover()
    super.applicationDidEnterBackground(application)
  }

  private func showPrivacyCover() {
    guard privacyCover == nil else { return }
    guard let window = privacyWindow() else { return }
    let cover = UIView(frame: window.bounds)
    cover.autoresizingMask = [.flexibleWidth, .flexibleHeight]
    cover.backgroundColor = UIColor.systemBackground
    cover.tag = 0x5092  // TASK-092 marker
    cover.isUserInteractionEnabled = false
    cover.accessibilityIdentifier = "ios-privacy-cover"
    window.addSubview(cover)
    privacyCover = cover
  }

  private func hidePrivacyCover() {
    privacyCover?.removeFromSuperview()
    privacyCover = nil
  }

  private func privacyWindow() -> UIWindow? {
    if let w = window { return w }
    return UIApplication.shared.connectedScenes
      .compactMap { $0 as? UIWindowScene }
      .flatMap { $0.windows }
      .first { $0.isKeyWindow }
  }
}
