#!/usr/bin/env bash
# TASK-098 — assert App Links / Universal Links registration + invite HTTPS parse.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
fail() { echo "ERROR: $*" >&2; exit 1; }

MANIFEST="$ROOT/mobile/android/app/src/main/AndroidManifest.xml"
PLIST="$ROOT/mobile/ios/Runner/Info.plist"
ENT="$ROOT/mobile/ios/Runner/Runner.entitlements"
INVITE="$ROOT/mobile/lib/invite/invite_id.dart"
DOCS="$ROOT/_config/ops/invite-app-links.md"
ASSET="$ROOT/_config/ops/association/assetlinks.json"
AASA="$ROOT/_config/ops/association/apple-app-site-association"

[[ -f "$MANIFEST" ]] || fail "missing AndroidManifest.xml"
[[ -f "$PLIST" ]] || fail "missing Info.plist"
[[ -f "$ENT" ]] || fail "missing Runner.entitlements"
[[ -f "$DOCS" ]] || fail "missing invite-app-links.md"
[[ -f "$ASSET" ]] || fail "missing assetlinks.json template"
[[ -f "$AASA" ]] || fail "missing apple-app-site-association template"

grep -q 'android:autoVerify="true"' "$MANIFEST" || fail "App Links must set autoVerify"
grep -q 'invite.sovereign.chat' "$MANIFEST" || fail "manifest must host invite.sovereign.chat"
grep -q 'android:scheme="sovereign"' "$MANIFEST" || fail "secondary sovereign scheme required"
grep -q 'CFBundleURLSchemes' "$PLIST" || fail "Info.plist must declare URL schemes"
grep -q 'sovereign' "$PLIST" || fail "Info.plist must include sovereign scheme"
grep -q 'applinks:invite.sovereign.chat' "$ENT" || fail "entitlements must list applinks host"
grep -q 'CODE_SIGN_ENTITLEMENTS = Runner/Runner.entitlements' \
  "$ROOT/mobile/ios/Runner.xcodeproj/project.pbxproj" \
  || fail "pbxproj must set CODE_SIGN_ENTITLEMENTS"
grep -q 'httpsInvitePrefix\|httpsInviteLink' "$INVITE" \
  || fail "InviteId must expose HTTPS invite links"
grep -q 'PendingInviteHost' "$ROOT/mobile/lib/security/gated_home.dart" \
  || fail "GatedHome must wrap PendingInviteHost after unlock"
grep -q 'InviteLinkListener' "$ROOT/mobile/lib/main.dart" \
  || fail "main must install InviteLinkListener"
grep -q 'REPLACE_WITH_UPLOAD_CERT_SHA256' "$ASSET" \
  || fail "assetlinks template must mark SHA256 placeholder"
grep -q 'REPLACE_TEAM_ID' "$AASA" || fail "aasa template must mark Team ID placeholder"

echo "OK: TASK-098 App Links / Universal Links wiring present"
echo "NOTE: live assetlinks / AASA hosting + cert fingerprints remain ops soft gap."
