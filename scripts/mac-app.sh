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
# Results, under target/release/bundle/macos/:
#   photoRx.app
#   photoRx_X.Y.Z_aarch64.zip   the app zipped, to send to someone
#
# No .dmg: making one has Finder lay out its window by AppleScript, which
# times out when Terminal may not control Finder or over SSH (-1712). A zip
# is as easy to install: double-click it, drag the app to Applications.
set -euo pipefail
cd "$(dirname "$0")/.."

[[ "$(uname -s)" == Darwin ]] || { echo "mac-app builds on macOS only" >&2; exit 1; }

# The target triple, for example aarch64-apple-darwin; Tauri expects it at
# the end of the sidecar's file name.
TRIPLE="$(rustc -vV | sed -n 's/^host: //p')"
SIDECAR=crates/photorx-desktop/binaries/photorx-$TRIPLE

# 1. The web GUI, which the server embeds, then the server itself.
#    dav1d (AVIF decoding, through the image crate) would otherwise link
#    Homebrew's dylib; this builds it from its source and links it in
#    (system-deps' "build internal"; needs meson and ninja, and fetches
#    dav1d's source with git). libjpeg-turbo is built in by Cargo.toml.
export SYSTEM_DEPS_DAV1D_BUILD_INTERNAL=always
(cd web && npm ci && npm run build)
cargo build --release -p photorx

# 2. The server copied where Tauri looks for the sidecar (gitignored).
mkdir -p "$(dirname "$SIDECAR")"
cp target/release/photorx "$SIDECAR"

# 3. The app, the sidecar included. "active" turns
#    bundling on for this build only (it is off for the Linux builds,
#    which the PKGBUILD and install-desktop.sh package themselves).
(cd crates/photorx-desktop && cargo tauri build --bundles app \
  --config '{"bundle":{"active":true,"externalBin":["binaries/photorx"]}}')

APP=target/release/bundle/macos/photoRx.app

# 4. Nothing outside macOS itself may be linked: a library from Homebrew
#    would be missing on another Mac. otool lists what each binary loads.
for bin in "$APP"/Contents/MacOS/*; do
  if otool -L "$bin" | tail -n +2 | grep -v -e '^[[:space:]]*/usr/lib/' -e '^[[:space:]]*/System/'; then
    echo "$bin loads a library from outside macOS (above): it would not run on another Mac" >&2
    exit 1
  fi
done

# 5. A zip to send. ditto keeps what a Mac app needs (its signature,
#    extended attributes), which plain zip can lose.
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
ZIP="target/release/bundle/macos/photoRx_${VERSION}_aarch64.zip"
rm -f "$ZIP"
ditto -c -k --keepParent "$APP" "$ZIP"

cat <<MSG

Built:
  $APP
  $ZIP   (to send to someone)

To install it on this Mac, replacing an older copy:
  rm -rf /Applications/photoRx.app
  cp -R $APP /Applications/
MSG
