import Flutter
import UIKit

/// UIScene lifecycle privacy cover (TASK-092). Soft gap: full Xcode device lab
/// required to screenshot-verify app-switcher; CI path is macos + Xcode build.
class SceneDelegate: FlutterSceneDelegate {
  private var privacyCover: UIView?

  override func sceneWillResignActive(_ scene: UIScene) {
    showPrivacyCover(on: scene)
    super.sceneWillResignActive(scene)
  }

  override func sceneDidEnterBackground(_ scene: UIScene) {
    showPrivacyCover(on: scene)
    super.sceneDidEnterBackground(scene)
  }

  override func sceneDidBecomeActive(_ scene: UIScene) {
    hidePrivacyCover()
    super.sceneDidBecomeActive(scene)
  }

  private func showPrivacyCover(on scene: UIScene) {
    guard privacyCover == nil else { return }
    guard let windowScene = scene as? UIWindowScene else { return }
    guard let window = windowScene.windows.first(where: { $0.isKeyWindow })
            ?? windowScene.windows.first else { return }
    let cover = UIView(frame: window.bounds)
    cover.autoresizingMask = [.flexibleWidth, .flexibleHeight]
    cover.backgroundColor = UIColor.systemBackground
    cover.tag = 0x5092
    cover.isUserInteractionEnabled = false
    cover.accessibilityIdentifier = "ios-privacy-cover"
    window.addSubview(cover)
    privacyCover = cover
  }

  private func hidePrivacyCover() {
    privacyCover?.removeFromSuperview()
    privacyCover = nil
  }
}
