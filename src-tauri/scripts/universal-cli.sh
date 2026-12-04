#!/bin/sh
# macOS universal build: Tauri merges only the app binary of the two
# architectures (lipo), then wants the universal claude-launcher too.
# Runs as beforeBundleCommand (src-tauri/tauri.macos-universal.conf.json).
set -eu
cd "$(dirname "$0")/.."
out=target/universal-apple-darwin/release
mkdir -p "$out"
for arch in aarch64-apple-darwin x86_64-apple-darwin; do
  if [ ! -f "target/$arch/release/claude-launcher" ]; then
    cargo build --release --bin claude-launcher --target "$arch"
  fi
done
lipo -create -output "$out/claude-launcher" \
  target/aarch64-apple-darwin/release/claude-launcher \
  target/x86_64-apple-darwin/release/claude-launcher
