# Invite App Links / Universal Links (TASK-098)

**Canonical host:** `invite.sovereign.chat`  
**Path:** `/u/<Sov_ID>`  
**Primary URL:** `https://invite.sovereign.chat/u/Sov_…`  
**Secondary (spoofable):** `sovereign://u/Sov_…` — always unlock-then-confirm

## Soft gap (ops / human)

Live DNS + HTTPS hosting of association files, Apple Team ID, and Android
signing-cert SHA-256 fingerprints are **not** committed. Until hosted:

- `autoVerify` App Links will not pass Digital Asset Links verification
- iOS Universal Links will not open the app from Safari (custom scheme still works)

Templates below ship in-repo for operators to publish.

## Android — Digital Asset Links

Publish at:

`https://invite.sovereign.chat/.well-known/assetlinks.json`

Template: [`association/assetlinks.json`](association/assetlinks.json)

Replace `REPLACE_WITH_UPLOAD_CERT_SHA256` with the Play upload / app signing
certificate SHA-256 (colon-separated hex, uppercase), from:

```bash
keytool -list -v -keystore upload.jks
# or Play Console → App signing → SHA-256 certificate fingerprint
```

Package name: `chat.sovereign.sovereignchat`

Verify:

```bash
adb shell pm get-app-links chat.sovereign.sovereignchat
```

## iOS — Apple App Site Association

Publish at (no file extension, `application/json`):

`https://invite.sovereign.chat/.well-known/apple-app-site-association`

Template: [`association/apple-app-site-association`](association/apple-app-site-association)

Replace `REPLACE_TEAM_ID` with the Apple Developer Team ID.  
App ID: `REPLACE_TEAM_ID.chat.sovereign.sovereignchat`

Associated Domains entitlement (in app): `applinks:invite.sovereign.chat`

## Client behavior

1. OS opens HTTPS (preferred) or `sovereign://` into the app.
2. `InviteLinkListener` → `DeepLinkRouter.capture` (peer id only).
3. User unlocks (PIN / biometric gate).
4. `PendingInviteHost` shows confirm dialog — **never** silent add.
5. Continue → `AddContactScreen` prefilled; user taps **Start chat**.

## Sibling-app spoof note

Custom schemes can be claimed by another app. Prefer verified HTTPS links.
Even if spoofed, SovereignChat never adds a contact without unlock + confirm.
