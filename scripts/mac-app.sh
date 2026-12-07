#!/usr/bin/env bash
# Build photoRx.app and its .dmg on a Mac (Apple Silicon), with the server
# inside the app. docs/macos.md has the one-time setup this needs.
#
#   scripts/mac-app.sh           (or: just mac-app)
#
# The window runs `photorx serve` as a separate program and looks for it
# beside its own binary, which in an app is photoRx.app/Contents/MacOS/.
# Tauri puts it there from bundle.externalBin (a "sidecar"). That setting
# is given here with --config rather than written into tauri.conf.json:
# Tauri wants a sidecar file for whatever machine builds, and the Linux
# builds have none.
#
# Results, under target/release/bundle/:
#   macos/photoRx.app
#   dmg/photoRx_X.Y.Z_aarch64.dmg
set -euo pipefail
cd "$(dirname "$0")/.."

[[ "$(uname -s)" == Darwin ]] || { echo "mac-app builds on macOS only" >&2; exit 1; }

# The target triple, for example aarch64-apple-darwin; Tauri expects it at
# the end of the sidecar's file name.
TRIPLE="$(rustc -vV | sed -n 's/^host: //p')"
SIDECAR=crates/photorx-desktop/binaries/photorx-$TRIPLE

# 1. The web GUI, which the server embeds, then the server itself.
(cd web && npm ci && npm run build)
cargo build --release -p photorx

# 2. The server copied where Tauri looks for the sidecar (gitignored).
mkdir -p "$(dirname "$SIDECAR")"
cp target/release/photorx "$SIDECAR"

# 3. The app and the disk image, the sidecar included. "active" turns
#    bundling on for this build only (it is off for the Linux builds,
#    which the PKGBUILD and install-desktop.sh package themselves).
(cd crates/photorx-desktop && cargo tauri build --bundles app,dmg \
  --config '{"bundle":{"active":true,"externalBin":["binaries/photorx"]}}')

cat <<MSG

Built:
  target/release/bundle/macos/photoRx.app
  target/release/bundle/dmg/ (the .dmg)

To install it on this Mac, replacing an older copy:
  rm -rf /Applications/photoRx.app
  cp -R target/release/bundle/macos/photoRx.app /Applications/
MSG
