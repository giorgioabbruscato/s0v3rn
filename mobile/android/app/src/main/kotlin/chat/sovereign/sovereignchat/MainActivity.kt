package chat.sovereign.sovereignchat

import android.os.Bundle
import android.view.WindowManager
import io.flutter.embedding.android.FlutterFragmentActivity
import io.flutter.embedding.engine.FlutterEngine

/**
 * TASK-092: FLAG_SECURE blanks app-switcher / blocks casual screencap.
 * TASK-095: FlutterFragmentActivity required for `local_auth` biometric prompts.
 */
class MainActivity : FlutterFragmentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.setFlags(
            WindowManager.LayoutParams.FLAG_SECURE,
            WindowManager.LayoutParams.FLAG_SECURE,
        )
    }

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        flutterEngine.plugins.add(SovereignCryptoPlugin())
        flutterEngine.plugins.add(SensitiveClipboardPlugin())
        flutterEngine.plugins.add(IntegrityPlugin())
    }
}
