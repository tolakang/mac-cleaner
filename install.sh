#!/bin/bash
# One-line installer: downloads the latest Mac Cleaner app with curl and puts it in /Applications.
# Files fetched by curl are not quarantined, so macOS opens the app without the "cannot verify" warning.
set -euo pipefail
if [ "$(uname -s)" != "Darwin" ] || [ "$(uname -m)" != "arm64" ]; then
  echo "This build is for Apple Silicon Macs only." >&2; exit 1
fi
URL="https://github.com/tolakang/mac-cleaner/releases/latest/download/mac-cleaner-aarch64.dmg"
TMP="$(mktemp -d)"
curl -fsSL "$URL" -o "$TMP/mc.dmg"
MNT="$TMP/mnt"; mkdir -p "$MNT"
hdiutil attach "$TMP/mc.dmg" -mountpoint "$MNT" -nobrowse -quiet
rm -rf "/Applications/Mac Cleaner.app" 2>/dev/null || sudo rm -rf "/Applications/Mac Cleaner.app"
cp -R "$MNT/Mac Cleaner.app" /Applications/ 2>/dev/null || sudo cp -R "$MNT/Mac Cleaner.app" /Applications/
hdiutil detach "$MNT" -quiet
xattr -dr com.apple.quarantine "/Applications/Mac Cleaner.app" 2>/dev/null || true
echo "Installed: /Applications/Mac Cleaner.app"
open "/Applications/Mac Cleaner.app"
