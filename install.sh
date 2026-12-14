#!/bin/bash
# One-line installer: downloads the latest Apple Silicon build with curl
# (files fetched by curl are not quarantined, so Gatekeeper does not block them).
set -euo pipefail
if [ "$(uname -s)" != "Darwin" ] || [ "$(uname -m)" != "arm64" ]; then
  echo "This build is for Apple Silicon Macs only." >&2; exit 1
fi
URL="https://github.com/tolakang/mac-cleaner/releases/latest/download/mac-cleaner-aarch64-apple-darwin.tar.gz"
TMP="$(mktemp -d)"
curl -fsSL "$URL" -o "$TMP/mc.tar.gz"
tar xzf "$TMP/mc.tar.gz" -C "$TMP"
sudo mkdir -p /usr/local/bin
sudo install -m 755 "$TMP/mac-cleaner" /usr/local/bin/mac-cleaner
sudo xattr -d com.apple.quarantine /usr/local/bin/mac-cleaner 2>/dev/null || true
echo "Installed. Try: mac-cleaner scan"
