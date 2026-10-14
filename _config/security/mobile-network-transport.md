# Mobile network transport (TASK-102 / TASK-093 / TASK-090)

**MASVS:** MASVS-NETWORK-1, MASVS-CODE-1

## Android

| Control | Location | Policy |
|---------|----------|--------|
| `INTERNET` | **main** `AndroidManifest.xml` (TASK-102) | Required for release messenger networking |
| Debug/profile `INTERNET` | `src/debug|profile` overlays | Redundant with main; kept for Flutter tooling clarity |
| NSC cleartext | `network_security_config.xml` (TASK-093) | **Denied** in main/release/profile; debug allowlists localhost / `10.0.2.2` only |
| Node URL policy | `NodeConfig` (TASK-093) | Release: HTTPS only; debug: loopback cleartext only |
| Certificate pinning | `PinnedHttpClient` / SPKI (TASK-090) | HTTPS pins; not a substitute for INTERNET/NSC |

## iOS

| Control | Location | Policy |
|---------|----------|--------|
| ATS | `Info.plist` → `NSAppTransportSecurity` | `NSAllowsArbitraryLoads` = **false** (TASK-102; no cleartext exceptions) |
| Local networking | — | Use HTTPS node URLs; no ATS exception domains for lab |

## Debug vs release

| Flavor | INTERNET | Cleartext HTTP |
|--------|-----------|----------------|
| **release** | main manifest | Blocked (NSC + Dart + ATS) |
| **profile** | main (+ overlay) | Blocked (NSC matches main) |
| **debug** | main (+ overlay) | Localhost / emulator bridge only |

## Commands

```bash
./scripts/check_release_internet_ats.sh
./scripts/check_android_nsc_cleartext.sh
cd mobile && flutter test test/node_config_test.dart
```
