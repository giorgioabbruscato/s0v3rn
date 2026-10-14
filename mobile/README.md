# SovereignChat mobile (Flutter)

Privacy-first messenger client. Cryptography stays in Rust FFI; Dart must not implement crypto.

## Toolchain pins (FEAT-044)

| Tool | Pin / note |
|------|------------|
| Flutter | **3.47.7** stable (matches CI `FLUTTER_VERSION`) |
| Dart | 3.13.5 (from Flutter SDK) |
| JDK | 17 (Temurin or Homebrew `openjdk@17`) |
| Android SDK | Platform **36**, Build-Tools **36.0.0** (+ 28.0.3 for Flutter doctor), NDK **28.2.13676358** |
| iOS | Full **Xcode** (not Command Line Tools alone); build with `--no-codesign` for CI/lab |

## Device builds (FEAT/TASK-044)

### CI (authoritative for both platforms)

Workflow: [`.github/workflows/mobile-device-builds.yml`](../.github/workflows/mobile-device-builds.yml)

- `android-apk`: `flutter build apk --release -PallowDebugReleaseSigning=true` on `ubuntu-latest` (lab only)
- `ios-no-codesign`: `flutter build ios --release --no-codesign` on `macos-latest`
- Artifacts uploaded for M5 consumption (lab debug-signed APK when opt-in; no store secrets)

### Release signing (TASK-089 / FEAT-087)

| Path | Signing | Claim |
|------|---------|--------|
| Lab / FEAT-044 CI | `-PallowDebugReleaseSigning=true` | **Not** production |
| Operator / store candidate | `keystore.properties` or `ANDROID_UPLOAD_*` env | Upload-key signed |
| CI gate | [`android-release-signing.yml`](../.github/workflows/android-release-signing.yml) + [`scripts/check_android_release_signing.sh`](../scripts/check_android_release_signing.sh) | Fails on `CN=Android Debug` |

### R8 + Dart obfuscation (TASK-101)

| Layer | Mechanism |
|-------|-----------|
| Android JVM | R8 `isMinifyEnabled` / `isShrinkResources` + `proguard-rules.pro` |
| Dart (Android/iOS) | `flutter build … --obfuscate --split-debug-info=build/debug-info` |

```bash
./scripts/build_android_release.sh apk -- -PallowDebugReleaseSigning=true   # lab
./scripts/build_android_release.sh appbundle                                 # store candidate
./scripts/check_r8_dart_obfuscation.sh
```

**Never commit** `build/debug-info/` or R8 `mapping.txt` — archive privately (CI
symbol artifacts, operator vault) for crash symbolication. Soft gap: dex name
inspection / symbolicate dry-run after a full release build on CI/host SDK.


- Example (no secrets): `mobile/android/keystore.properties.example`
- Human upload key enrollment: [#13](https://github.com/giorgioabbruscato/s0v3rn/issues/13)
- Store publish (never from agents): [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9)
- Runbook: [`_config/store/packaging-runbook.md`](../_config/store/packaging-runbook.md)

### Host script

```bash
# From repo root — skips platforms whose toolchain is missing unless --strict
./scripts/mobile_device_builds.sh          # both
./scripts/mobile_device_builds.sh android
./scripts/mobile_device_builds.sh ios
```

Expected artifacts:

- Android: `mobile/build/app/outputs/flutter-apk/app-release.apk`
- iOS: `mobile/build/ios/iphoneos/Runner.app`

Evidence: `stages/03_verify/output/verify-notes-feat-044.md`

## Verification scan path (FEAT/TASK-045)

Simulate → plugin path:

| Mode | When | How |
|------|------|-----|
| **Live camera** | Production / device lab | `VerificationScreen` with no `onSimulateScan` / `scanSession` → `QrCameraScannerPage` (`mobile_scanner`) |
| **Simulate (CI)** | `flutter test` / no camera | Inject `onSimulateScan` or `QrScanSession.simulate(...)`; keep `useLiveCamera: false` in tests that must not open camera |
| **Payload injection** | Widget tests | Hidden `qr-payload-input` field submits a `sovvk1:` string |

Permissions: Android `CAMERA` in `AndroidManifest.xml`; iOS `NSCameraUsageDescription` in `Info.plist`. Crypto stays in Rust/FFI — Dart only transports public verifying-key bytes.

Manual lighting + 5-participant residuals: GitHub issues [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3), [#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4). Evidence: `stages/03_verify/output/verify-notes-feat-045.md`.

### Camera lighting QA (FEAT/TASK-066)

```bash
./scripts/camera_lighting_qa.sh   # CI proxy + verification tests
```

CI proxy asserts payload decode under the &lt;3s good-lighting budget and paints QR under dim/glare `ColorFilter`s. Live optical bright/dim/glare on a physical camera remains soft gap [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3). Device timing: `QrCameraScannerPage.lastDecodeLatency`. Evidence: `stages/03_verify/output/camera-lighting-qa.md`.

## Mobile beta M5 / Wave A chat (FEAT/TASK-051, FEAT-070)

Home shell tabs: **Identity** (Keychain/Keystore sealed blobs) · **Verify** · **Chat** (conversation list / thread / composer via FEAT-070) · **Devices**.

`ChatSmokeClient` remains the ciphertext REST transport adapter for conversation send/fetch (and `./scripts/mobile_chat_smoke.sh` for local-node transport tests). It is not the HomeShell Chat tab UI.

```bash
cd mobile && flutter test
./scripts/mobile_device_builds.sh android   # host APK
./scripts/mobile_chat_smoke.sh              # local sovereign-node ciphertext send+receive
```

Soft gaps: host iOS needs full Xcode (CI `ios-no-codesign`); iOS FFI staticlib soft-gap (TASK-087); transport smoke is ciphertext REST only. Evidence: `stages/03_verify/output/verify-notes-feat-051.md`, `stages/02_implement/output/implement-notes-wave-a.md`.

## Integrity policy (TASK-099)

Local jailbreak/root heuristics via `IntegrityPlugin` (`sovereign.integrity`).
Default **standard**: `unknown` → acknowledge before unlock; `compromised` →
`IntegrityFailScreen`. **highRisk** dart-define fail-closes on unknown. Policy:
`_config/security/integrity-policy.md`. Residual: heuristics bypassable —
PIN/AEAD primary. CI: `./scripts/check_integrity_policy.sh`.

## Invite App Links (TASK-098)

Primary share URL: `https://invite.sovereign.chat/u/<Sov_ID>` (Android App
Links + iOS Universal Links). Custom `sovereign://u/…` is secondary. Links
capture into `DeepLinkRouter`; after unlock, `PendingInviteHost` confirms —
never silent add. Ops hosting: `_config/ops/invite-app-links.md` (soft gap
until assetlinks / AASA published). CI: `./scripts/check_app_links.sh`.

## Sealed conversation persistence (TASK-097)

Durable chat/safety state uses Keystore/Keychain-sealed ciphertext-only blobs
(`SealedConversationStore` / `SealedMuteBlockStore`). Plaintext bodies and
previews stay in RAM; lock strips session secrets; logout wipes durable keys.
Native SQLCipher `local.db` (FEAT-047) is a soft gap — same policy when wired.
CI: `./scripts/check_sealed_conversation_persistence.sh`.

## Sensitive clipboard (TASK-096)

Invite / device copy paths use `SensitiveClipboard` (`sovereign.clipboard`):
Android 13+ `EXTRA_IS_SENSITIVE`, iOS pasteboard expiration (~60s) + Dart
auto-clear, snackbar warning. Recovery / PIN / sealed blobs have no kind and
must never use this helper. CI: `./scripts/check_sensitive_clipboard.sh`.
Device-lab overlay/TTL: human soft gap.

## Biometric session gate (TASK-095)

Optional OS biometric via `local_auth` (`HostBiometricGate`). **PIN remains the
AEAD root** — biometric success never unseals identity; unlock UI still requires
PIN. Android uses `FlutterFragmentActivity` + `USE_BIOMETRIC`. iOS:
`NSFaceIDUsageDescription`. Biometric-bound Keystore wrap deferred.
CI: `./scripts/check_local_auth_biometric.sh`. Device-lab OS prompt: human.

## Secure storage (TASK-094)

`SovereignSecureStorage` configures `flutter_secure_storage` v11 explicitly:
Android Keystore RSA-OAEP + AES-GCM (`storageNamespace: chat.sovereign.secure`),
iOS `first_unlock_this_device`. Used by sealed identity + PIN lockout stores.
Migration: [`_config/secure-storage-migration.md`](../_config/secure-storage-migration.md).
CI: `./scripts/check_android_secure_storage.sh`.

## Cleartext / HTTPS policy (TASK-093)

- Android NSC: `cleartextTrafficPermitted="false"` (main/release); debug allowlists
  `localhost` / `127.0.0.1` / `10.0.2.2` only
- Dart `NodeConfig`: release rejects all `http://`; debug loopback only (ack cannot
  enable remote cleartext)
- CI: `./scripts/check_android_nsc_cleartext.sh`

## Release INTERNET + ATS (TASK-102)

- Android: `INTERNET` on **main** manifest (release networking); debug/profile overlays
  keep a redundant declaration for tooling clarity
- iOS: `NSAppTransportSecurity` → `NSAllowsArbitraryLoads` = false (no cleartext exceptions)
- Must stay paired with TASK-093 NSC + HTTPS-only NodeConfig
- Policy: [`_config/security/mobile-network-transport.md`](../_config/security/mobile-network-transport.md)
- CI: `./scripts/check_release_internet_ats.sh`

## Screenshot / app-switcher (TASK-092)

- Android: `FLAG_SECURE` on `MainActivity` (blocks casual screencap; blanks Recents)
- iOS: privacy `UIView` cover on resign/background (`AppDelegate` + `SceneDelegate`)
- Flutter: `ScreenPrivacyGuard` overlay when inactive/paused
- CI: `./scripts/check_screenshot_protection.sh`
- Soft gap: iOS device visual verify needs full Xcode (see verify-notes-task-092)

## Android backup (TASK-091)

Release/main manifest sets `android:allowBackup="false"` plus exclude-all
`backup_rules` / `dataExtractionRules` (cloud + device transfer). CI:
`./scripts/check_android_allow_backup.sh`. Future SQLCipher DBs (FEAT-047) must
stay under `databases/` so `domain="database"` exclusions apply.

## TLS SPKI pinning (TASK-090)

HTTPS home-node URLs require **primary + backup** SPKI pins (Base64 SHA-256 of
SubjectPublicKeyInfo). The Dart client uses a trust-roots-disabled
`SecurityContext` so user-installed CAs cannot bypass pins. Rotation:
[`_config/tls-pin-rotation.md`](../_config/tls-pin-rotation.md). Cleartext
`http://127.0.0.1` lab paths remain unpinned.

## Tests

```bash
cd mobile && flutter test
```

## Out of scope here

App Store / Play Store codesign and upload (Roadmap Task 10.1). Desktop/web Out of M5.
