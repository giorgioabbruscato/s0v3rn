# Secure storage migration (TASK-094)

## Backend (flutter_secure_storage 11.x)

Jetpack `EncryptedSharedPreferences` is **removed** upstream. Storage uses
Android Keystore key wrapping + AES-GCM for values:

| Option | Value |
|--------|--------|
| `keyCipherAlgorithm` | `RSA_ECB_OAEPwithSHA_256andMGF1Padding` |
| `storageCipherAlgorithm` | `AES_GCM_NoPadding` |
| `migrateOnAlgorithmChange` | `true` |
| `migrateWithBackup` | `true` |
| `storageNamespace` | `chat.sovereign.secure` |
| `preferencesKeyPrefix` | `sov` |
| iOS accessibility | `first_unlock_this_device` |

Factory: `mobile/lib/identity/sovereign_secure_storage.dart`.

## Beta installs

Introducing a non-null `storageNamespace` isolates Keystore aliases and prefs
from the previous default namespace. **Existing sealed identities written under
the old default may not load.**

Operator / beta path:

1. Update app to a build that includes TASK-094.
2. If unlock shows “No sealed identity” / Keystore unavailable after upgrade:
   complete first-run identity create again (PIN + sealed blob). Guardians /
   mnemonic recovery still apply if the user has them.
3. Do **not** change `storageNamespace` / `preferencesKeyPrefix` again without a
   planned migration tool.

Algorithm-only upgrades within the same namespace are handled by
`migrateOnAlgorithmChange` + `migrateWithBackup`.

## Emulator prefs check (negative)

On API 23–36 emulator after saving a sealed identity:

```bash
adb shell run-as chat.sovereign.sovereignchat \
  cat shared_prefs/*.xml 2>/dev/null | head
```

Expect encrypted / non-plaintext sealed blobs (no raw AEAD plaintext, no PIN).
Values under the Sovereign namespace must not appear as cleartext base64 of the
fixture marker in world-readable paths.
