package chat.sovereign.sovereignchat

import io.flutter.embedding.engine.plugins.FlutterPlugin
import io.flutter.plugin.common.MethodCall
import io.flutter.plugin.common.MethodChannel
import io.flutter.plugin.common.MethodChannel.MethodCallHandler
import io.flutter.plugin.common.MethodChannel.Result
import java.nio.ByteBuffer
import java.nio.ByteOrder

/**
 * Wires Flutter MethodChannels `sovereign.identity` / `sovereign.message`
 * to the packaged `libsovereign_mobile_ffi.so` (sovereign-crypto C ABI + JNI).
 *
 * Contracts: `_config/ffi-flutter-identity.md`, `_config/ffi-flutter-message.md`.
 */
class SovereignCryptoPlugin : FlutterPlugin, MethodCallHandler {
    private var identityChannel: MethodChannel? = null
    private var messageChannel: MethodChannel? = null
    private var libraryLoaded = false
    private var loadError: String? = null

    companion object {
        private const val LIB = "sovereign_mobile_ffi"
    }

    override fun onAttachedToEngine(binding: FlutterPlugin.FlutterPluginBinding) {
        try {
            System.loadLibrary(LIB)
            libraryLoaded = true
        } catch (e: UnsatisfiedLinkError) {
            libraryLoaded = false
            loadError = e.message ?: "native library missing"
        }
        identityChannel = MethodChannel(binding.binaryMessenger, "sovereign.identity").also {
            it.setMethodCallHandler(this)
        }
        messageChannel = MethodChannel(binding.binaryMessenger, "sovereign.message").also {
            it.setMethodCallHandler(this)
        }
    }

    override fun onDetachedFromEngine(binding: FlutterPlugin.FlutterPluginBinding) {
        identityChannel?.setMethodCallHandler(null)
        messageChannel?.setMethodCallHandler(null)
        identityChannel = null
        messageChannel = null
    }

    override fun onMethodCall(call: MethodCall, result: Result) {
        if (!libraryLoaded) {
            result.error(
                "NATIVE_MISSING",
                loadError
                    ?: "libsovereign_mobile_ffi.so not packaged — run scripts/build_mobile_ffi.sh",
                null,
            )
            return
        }
        try {
            when (call.method) {
                "generate_and_seal" -> {
                    val pin = call.argument<String>("pin")
                        ?: return result.error("INVALID_ARG", "pin required", null)
                    val packed = nativeGenerateAndSeal(pin)
                    val buf = ByteBuffer.wrap(packed).order(ByteOrder.BIG_ENDIAN)
                    val pidLen = buf.int
                    val publicIdBytes = ByteArray(pidLen)
                    buf.get(publicIdBytes)
                    val sealed = ByteArray(buf.remaining())
                    buf.get(sealed)
                    result.success(
                        mapOf(
                            "public_id" to String(publicIdBytes, Charsets.UTF_8),
                            "sealed_blob" to sealed,
                        ),
                    )
                }
                "unseal" -> {
                    val sealed = call.argument<ByteArray>("sealed_blob")
                        ?: return result.error("INVALID_ARG", "sealed_blob required", null)
                    val pin = call.argument<String>("pin")
                        ?: return result.error("INVALID_ARG", "pin required", null)
                    result.success(nativeUnseal(sealed, pin))
                }
                "seal" -> {
                    val conversationId = call.argument<String>("conversation_id")
                        ?: return result.error("INVALID_ARG", "conversation_id required", null)
                    val plaintext = call.argument<ByteArray>("plaintext")
                        ?: return result.error("INVALID_ARG", "plaintext required", null)
                    result.success(nativeMessageSeal(conversationId, plaintext))
                }
                "open" -> {
                    val conversationId = call.argument<String>("conversation_id")
                        ?: return result.error("INVALID_ARG", "conversation_id required", null)
                    val ciphertext = call.argument<ByteArray>("ciphertext")
                        ?: return result.error("INVALID_ARG", "ciphertext required", null)
                    result.success(nativeMessageOpen(conversationId, ciphertext))
                }
                else -> result.notImplemented()
            }
        } catch (e: IllegalStateException) {
            val code = e.message ?: "INTERNAL"
            result.error(code, code, null)
        } catch (e: Exception) {
            result.error("INTERNAL", e.message, null)
        }
    }

    private external fun nativeGenerateAndSeal(pin: String): ByteArray
    private external fun nativeUnseal(sealed: ByteArray, pin: String): String
    private external fun nativeMessageSeal(conversationId: String, plaintext: ByteArray): ByteArray
    private external fun nativeMessageOpen(conversationId: String, ciphertext: ByteArray): ByteArray
}
