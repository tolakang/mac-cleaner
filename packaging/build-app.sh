#!/bin/bash
# Run on macOS: builds dist/MacCleaner.app, dist/mac-cleaner-aarch64.dmg and the CLI tarball.
set -euo pipefail
cd "$(dirname "$0")/.."
TARGET=aarch64-apple-darwin
VERSION=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
cargo build --release --target $TARGET --features gui
OUT=dist; rm -rf "$OUT" dmgroot; mkdir -p "$OUT" dmgroot
REL=target/$TARGET/release

# --- .app bundle
APP="dmgroot/Mac Cleaner.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp $REL/MacCleaner "$APP/Contents/MacOS/MacCleaner"
sed "s/VERSION_PLACEHOLDER/$VERSION/g" packaging/Info.plist > "$APP/Contents/Info.plist"
# --- icon
ICONSET=$(mktemp -d)/AppIcon.iconset; mkdir -p "$ICONSET"
for s in 16 32 128 256 512; do
  sips -z $s $s packaging/icon.png --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
  sips -z $((s*2)) $((s*2)) packaging/icon.png --out "$ICONSET/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"
# --- ad-hoc sign (no paid Apple account needed)
codesign --force --deep -s - "$APP"

# --- DMG with drag-to-Applications
ln -s /Applications dmgroot/Applications
cat > dmgroot/READ-ME-FIRST.txt <<'TXT'
1. Drag "Mac Cleaner" onto the Applications folder.
2. Open it from Applications.
If macOS says it cannot verify the app: click Done, open System Settings >
Privacy & Security, scroll down and click "Open Anyway" next to Mac Cleaner.
(The app is not notarized because that needs a paid Apple Developer account.)
TXT
hdiutil create -volname "Mac Cleaner" -srcfolder dmgroot -ov -format UDZO "$OUT/mac-cleaner-aarch64.dmg"

# --- CLI tarball + checksums
tar czf "$OUT/mac-cleaner-aarch64-apple-darwin.tar.gz" -C $REL mac-cleaner
(cd "$OUT" && shasum -a 256 * > SHA256SUMS.txt)
ls -la "$OUT"
