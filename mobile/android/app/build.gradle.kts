import java.io.FileInputStream
import java.util.Properties

plugins {
    id("com.android.application")
    // The Flutter Gradle Plugin must be applied after the Android and Kotlin Gradle plugins.
    id("dev.flutter.flutter-gradle-plugin")
}

// TASK-089: release signing from env / keystore.properties — never commit secrets.
// Lab CI may pass -PallowDebugReleaseSigning=true (explicit; not production).
val keystorePropertiesFile = rootProject.file("keystore.properties")
val keystoreProperties = Properties()
if (keystorePropertiesFile.exists()) {
    keystoreProperties.load(FileInputStream(keystorePropertiesFile))
}

fun propOrEnv(name: String): String? {
    val fromProps = keystoreProperties.getProperty(name)?.takeIf { it.isNotBlank() }
    if (fromProps != null) return fromProps
    return System.getenv(name)?.takeIf { it.isNotBlank() }
}

val uploadStoreFilePath =
    propOrEnv("storeFile")
        ?: propOrEnv("ANDROID_UPLOAD_KEYSTORE")
val uploadStorePassword =
    propOrEnv("storePassword")
        ?: propOrEnv("ANDROID_UPLOAD_KEYSTORE_PASSWORD")
val uploadKeyAlias =
    propOrEnv("keyAlias")
        ?: propOrEnv("ANDROID_UPLOAD_KEY_ALIAS")
val uploadKeyPassword =
    propOrEnv("keyPassword")
        ?: propOrEnv("ANDROID_UPLOAD_KEY_PASSWORD")

val hasUploadSigning =
    !uploadStoreFilePath.isNullOrBlank() &&
        !uploadStorePassword.isNullOrBlank() &&
        !uploadKeyAlias.isNullOrBlank() &&
        !uploadKeyPassword.isNullOrBlank() &&
        file(uploadStoreFilePath!!).isFile

val allowDebugReleaseSigning =
    (project.findProperty("allowDebugReleaseSigning") as String?) == "true" ||
        System.getenv("ALLOW_DEBUG_RELEASE_SIGNING") == "true"

android {
    namespace = "chat.sovereign.sovereignchat"
    compileSdk = flutter.compileSdkVersion
    ndkVersion = flutter.ndkVersion

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    defaultConfig {
        // TODO: Specify your own unique Application ID (https://developer.android.com/studio/build/application-id.html).
        applicationId = "chat.sovereign.sovereignchat"
        // You can update the following values to match your application needs.
        // For more information, see: https://flutter.dev/to/review-gradle-config.
        minSdk = flutter.minSdkVersion
        targetSdk = flutter.targetSdkVersion
        // Uses the version code from pubspec.yaml. When using split APKs, 1000 * ABI_VERSION
        // is added automatically by Flutter. (https://developer.android.com/studio/build/configure-apk-splits#configure-APK-versions)
        // You can force using the value of versionCode by specifying the `-P force-version-code-ignoring-abi=true`
        // flag during build.
        versionCode = flutter.versionCode
        versionName = flutter.versionName
    }

    signingConfigs {
        if (hasUploadSigning) {
            create("release") {
                storeFile = file(uploadStoreFilePath!!)
                storePassword = uploadStorePassword
                keyAlias = uploadKeyAlias
                keyPassword = uploadKeyPassword
            }
        }
    }

    buildTypes {
        release {
            // TASK-101: R8 minify/shrink (Dart obfuscation via flutter --obfuscate).
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
            when {
                hasUploadSigning -> {
                    signingConfig = signingConfigs.getByName("release")
                }
                allowDebugReleaseSigning -> {
                    // Explicit lab opt-in only (mobile-device-builds.yml). Not a production claim.
                    signingConfig = signingConfigs.getByName("debug")
                    logger.warn(
                        "TASK-089: release is debug-signed (allowDebugReleaseSigning). " +
                            "Not for store / production. See issue #13.",
                    )
                }
                else -> {
                    throw GradleException(
                        "TASK-089: release signing requires upload keystore " +
                            "(keystore.properties or ANDROID_UPLOAD_* env) " +
                            "or explicit -PallowDebugReleaseSigning=true for lab only. " +
                            "Human key material: https://github.com/giorgioabbruscato/s0v3rn/issues/13",
                    )
                }
            }
        }
    }
}

kotlin {
    compilerOptions {
        jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17
    }
}

flutter {
    source = "../.."
}
