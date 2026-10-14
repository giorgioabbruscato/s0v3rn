#!/usr/bin/env bash
# TASK-091 — assert Android release source manifest disables Auto Backup.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
MANIFEST="$ROOT/mobile/android/app/src/main/AndroidManifest.xml"
BACKUP_XML="$ROOT/mobile/android/app/src/main/res/xml/backup_rules.xml"
EXTRACT_XML="$ROOT/mobile/android/app/src/main/res/xml/data_extraction_rules.xml"

fail() { echo "ERROR: $*" >&2; exit 1; }

[[ -f "$MANIFEST" ]] || fail "missing $MANIFEST"
[[ -f "$BACKUP_XML" ]] || fail "missing $BACKUP_XML"
[[ -f "$EXTRACT_XML" ]] || fail "missing $EXTRACT_XML"

grep -q 'android:allowBackup="false"' "$MANIFEST" \
  || fail "AndroidManifest must set android:allowBackup=\"false\" (TASK-091)"

grep -q 'android:fullBackupContent="@xml/backup_rules"' "$MANIFEST" \
  || fail "AndroidManifest must reference @xml/backup_rules"

grep -q 'android:dataExtractionRules="@xml/data_extraction_rules"' "$MANIFEST" \
  || fail "AndroidManifest must reference @xml/data_extraction_rules"

# Must not re-enable backup in main manifest.
if grep -E 'android:allowBackup="true"' "$MANIFEST" >/dev/null; then
  fail "allowBackup=true is forbidden in main manifest"
fi

for domain in root file database sharedpref external; do
  grep -q "domain=\"$domain\"" "$BACKUP_XML" \
    || fail "backup_rules.xml must exclude domain=$domain"
  grep -q "domain=\"$domain\"" "$EXTRACT_XML" \
    || fail "data_extraction_rules.xml must exclude domain=$domain"
done

grep -q 'cloud-backup' "$EXTRACT_XML" || fail "data_extraction_rules missing cloud-backup"
grep -q 'device-transfer' "$EXTRACT_XML" || fail "data_extraction_rules missing device-transfer"

echo "OK: TASK-091 allowBackup=false + extraction/backup exclusion rules present"
