#!/bin/bash
# Double-click to install mac-cleaner into /usr/local/bin
cd "$(dirname "$0")"
sudo mkdir -p /usr/local/bin
sudo cp mac-cleaner /usr/local/bin/mac-cleaner
sudo xattr -d com.apple.quarantine /usr/local/bin/mac-cleaner 2>/dev/null || true
sudo chmod +x /usr/local/bin/mac-cleaner
echo
echo "Installed. Open a new Terminal and run:  mac-cleaner scan"
read -n 1 -s -r -p "Press any key to close."
