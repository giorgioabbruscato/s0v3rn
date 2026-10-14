package chat.sovereign.sovereignchat

import android.os.Build
import io.flutter.embedding.engine.plugins.FlutterPlugin
import io.flutter.plugin.common.MethodCall
import io.flutter.plugin.common.MethodChannel
import io.flutter.plugin.common.MethodChannel.MethodCallHandler
import io.flutter.plugin.common.MethodChannel.Result
import java.io.File

/**
 * TASK-099: MethodChannel `sovereign.integrity` — heuristic root signals.
 *
 * Residual: heuristics are bypassable; not a substitute for PIN/AEAD.
 * Soft gap: Play Integrity / commercial RASP not wired.
 */
class IntegrityPlugin : FlutterPlugin, MethodCallHandler {
    private var channel: MethodChannel? = null

    override fun onAttachedToEngine(binding: FlutterPlugin.FlutterPluginBinding) {
        channel = MethodChannel(binding.binaryMessenger, "sovereign.integrity").also {
            it.setMethodCallHandler(this)
        }
    }

    override fun onDetachedFromEngine(binding: FlutterPlugin.FlutterPluginBinding) {
        channel?.setMethodCallHandler(null)
        channel = null
    }

    override fun onMethodCall(call: MethodCall, result: Result) {
        when (call.method) {
            "check" -> result.success(probe())
            else -> result.notImplemented()
        }
    }

    private fun probe(): Map<String, String> {
        val hits = mutableListOf<String>()
        val suPaths = listOf(
            "/system/bin/su",
            "/system/xbin/su",
            "/sbin/su",
            "/system/sd/xbin/su",
            "/system/bin/failsafe/su",
            "/data/local/su",
            "/data/local/bin/su",
            "/data/local/xbin/su",
            "/sbin/.magisk",
        )
        for (path in suPaths) {
            if (File(path).exists()) {
                hits.add("su_path")
                break
            }
        }
        val tags = Build.TAGS
        if (tags != null && tags.contains("test-keys")) {
            hits.add("test_keys")
        }
        // Which() style: which su
        try {
            val proc = Runtime.getRuntime().exec(arrayOf("/system/bin/which", "su"))
            if (proc.inputStream.bufferedReader().readLine()?.isNotBlank() == true) {
                hits.add("which_su")
            }
            proc.destroy()
        } catch (_: Exception) {
            // Ignore — absence of which is fine.
        }

        return if (hits.isNotEmpty()) {
            mapOf(
                "status" to "compromised",
                "reason" to "Root indicators present (${hits.joinToString(",")})",
            )
        } else {
            mapOf("status" to "ok", "reason" to "")
        }
    }
}
