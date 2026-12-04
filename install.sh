#!/bin/bash
# Installs the latest Claude Launcher in /Applications (macOS).
#
#   curl -fsSL https://raw.githubusercontent.com/Hoax017/claude-multi-launcher/main/install.sh | bash
#
# The app is not notarized by Apple. A file downloaded by curl carries no
# quarantine flag, so Gatekeeper does not block the app installed this way.
set -euo pipefail

URL="https://github.com/Hoax017/claude-multi-launcher/releases/latest/download/Claude-Launcher-macos.dmg"
APP="/Applications/Claude Launcher.app"

if [ "$(uname -s)" != "Darwin" ]; then
  echo "This script is for macOS. Other systems: https://github.com/Hoax017/claude-multi-launcher/releases/latest" >&2
  exit 1
fi

TMP="$(mktemp -d)"
MNT=""
cleanup() {
  if [ -n "$MNT" ]; then hdiutil detach "$MNT" -quiet || true; fi
  rm -rf "$TMP"
}
trap cleanup EXIT

echo "Downloading Claude Launcher..."
curl -fL --progress-bar "$URL" -o "$TMP/ClaudeLauncher.dmg"

MNT="$(hdiutil attach -nobrowse -readonly "$TMP/ClaudeLauncher.dmg" | awk -F'\t' '/\/Volumes\//{print $NF; exit}')"
if [ -z "$MNT" ] || [ ! -d "$MNT/Claude Launcher.app" ]; then
  echo "Could not open the downloaded disk image." >&2
  exit 1
fi

# Quit a running copy so it can be replaced.
osascript -e 'tell application id "io.github.claude-switcher.launcher" to quit' >/dev/null 2>&1 || true

echo "Installing to $APP..."
rm -rf "$APP"
ditto "$MNT/Claude Launcher.app" "$APP"
xattr -dr com.apple.quarantine "$APP" 2>/dev/null || true

echo "Done. Opening Claude Launcher."
open "$APP"
