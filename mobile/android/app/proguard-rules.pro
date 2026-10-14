# TASK-101 — R8 / ProGuard keep rules for Flutter + SovereignChat host plugins.
# Mapping output: build/app/outputs/mapping/release/mapping.txt (gitignored via build/).

# Flutter engine / embedding
-keep class io.flutter.app.** { *; }
-keep class io.flutter.plugin.** { *; }
-keep class io.flutter.util.** { *; }
-keep class io.flutter.view.** { *; }
-keep class io.flutter.** { *; }
-keep class io.flutter.plugins.** { *; }
-dontwarn io.flutter.embedding.**
-dontwarn io.flutter.plugin.**

# App MethodChannel / FlutterPlugin hosts (JNI + reflection entry points)
-keep class chat.sovereign.sovereignchat.** { *; }
-keepclassmembers class chat.sovereign.sovereignchat.** {
    @android.webkit.JavascriptInterface <methods>;
    native <methods>;
}

# Keep native methods for packaged libsovereign_mobile_ffi.so
-keepclasseswithmembernames class * {
    native <methods>;
}

# Play Core / deferred components (Flutter tooling may reference)
-dontwarn com.google.android.play.core.splitcompat.**
-dontwarn com.google.android.play.core.splitinstall.**
-dontwarn com.google.android.play.core.tasks.**

# Gson / reflective JSON used by some plugins
-keepattributes Signature
-keepattributes *Annotation*
-keepattributes SourceFile,LineNumberTable
-renamesourcefileattribute SourceFile
