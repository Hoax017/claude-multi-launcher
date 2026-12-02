#!/bin/sh
# Regenerates background.png from background.html.
# 1320x800 pixels tagged 144 dpi: Finder shows it at 660x400 points, sharp on Retina.
# Needs Google Chrome. Run from anywhere: sh src-tauri/dmg/render.sh
set -e
cd "$(dirname "$0")"
CHROME="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
"$CHROME" --headless=new --disable-gpu --hide-scrollbars \
  --force-device-scale-factor=2 --window-size=660,400 \
  --screenshot="$PWD/background.png" "file://$PWD/background.html" 2>/dev/null
sips -s dpiWidth 144 -s dpiHeight 144 background.png >/dev/null
