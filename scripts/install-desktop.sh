#!/usr/bin/env bash
# Build the desktop app and install it for the current user, so it shows up
# in the application launcher with its icon. Nothing goes outside ~/.local,
# and no root is needed. As glitchRx's script.
#
#   scripts/install-desktop.sh            build and install
#   scripts/install-desktop.sh --remove   uninstall (your data folder stays)
#
# Installs:
#   ~/.local/bin/photorx                the server, which the app runs
#   ~/.local/bin/photorx-desktop        the app
#   ~/.local/share/applications/photorx-desktop.desktop
#   ~/.local/share/icons/hicolor/{32x32,128x128,256x256,512x512}/apps/app.photorx.png
#   ~/.local/share/mime/packages/app.photorx.xml   (what a .phrx is, D-86)
#
# The launcher entry is named after the binary, which is the window's app
# id on Wayland (and its class on X11), so the desktop can match a running
# window to its icon.
set -euo pipefail
cd "$(dirname "$0")/.."

ID=app.photorx
ENTRY=photorx-desktop.desktop
BIN_DIR="$HOME/.local/bin"
APPS="$HOME/.local/share/applications"
ICONS="$HOME/.local/share/icons/hicolor"
SIZES=(32x32 128x128 256x256 512x512)
SOURCES=(32x32.png 128x128.png 128x128@2x.png icon.png)
MIME="$HOME/.local/share/mime"

refresh() {
  # Optional caches; harmless when the tools are missing.
  update-desktop-database "$APPS" 2>/dev/null || true
  gtk-update-icon-cache -q -t "$ICONS" 2>/dev/null || true
  update-mime-database "$MIME" 2>/dev/null || true
}

if [[ "${1:-}" == "--remove" ]]; then
  # Keep running's service, if the app wrote one here (0.15.0).
  UNIT="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user/photorx.service"
  if [[ -f "$UNIT" ]]; then
    systemctl --user disable --now photorx.service 2>/dev/null || true
    rm -f "$UNIT"
    systemctl --user daemon-reload 2>/dev/null || true
  fi
  rm -f "$BIN_DIR/photorx" "$BIN_DIR/photorx-desktop" "$APPS/$ENTRY" "$MIME/packages/$ID.xml"
  for s in "${SIZES[@]}"; do rm -f "$ICONS/$s/apps/$ID.png"; done
  refresh
  echo "photoRx desktop removed (the data folder, ~/.local/share/photorx, is kept)"
  exit 0
fi

# The GUI is embedded in the server at build time, so build it first.
(cd web && { [[ -d node_modules ]] || npm ci; } && npm run build)
cargo build --release -p photorx -p photorx-desktop

install -Dm755 target/release/photorx "$BIN_DIR/photorx"
install -Dm755 target/release/photorx-desktop "$BIN_DIR/photorx-desktop"
for i in "${!SIZES[@]}"; do
  install -Dm644 "crates/photorx-desktop/icons/${SOURCES[$i]}" "$ICONS/${SIZES[$i]}/apps/$ID.png"
done
install -Dm644 "crates/photorx-desktop/mime/$ID.xml" "$MIME/packages/$ID.xml"
install -d "$APPS"
cat > "$APPS/$ENTRY" <<DESKTOP
[Desktop Entry]
Type=Application
Name=photoRx
GenericName=Photo culling
Comment=Cull a photo library. Never changes its files.
Exec=$BIN_DIR/photorx-desktop %f
MimeType=application/vnd.photorx.project;
Icon=$ID
Terminal=false
Categories=Graphics;Photography;
StartupWMClass=photorx-desktop
DESKTOP
refresh
echo "installed: $BIN_DIR/photorx-desktop (and photorx beside it)"
echo "launcher entry: $APPS/$ENTRY"
