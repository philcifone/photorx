#!/bin/sh
# Make photoRx's icon PNGs from the two drawings in web/public: icon.svg
# (full bleed, for the PWA, iOS and the desktop app) and favicon.svg
# (rounded, for browser tabs). Run after changing either; needs
# rsvg-convert (librsvg), which only this script uses.
set -eu
cd "$(dirname "$0")/.."
pub=web/public
desk=crates/photorx-desktop/icons
png() { rsvg-convert -w "$2" -h "$2" "$1" -o "$3"; }
png $pub/icon.svg 512 $pub/icon-512.png
png $pub/icon.svg 512 $pub/icon-maskable-512.png
png $pub/icon.svg 192 $pub/icon-192.png
png $pub/icon.svg 180 $pub/apple-touch-icon.png
png $pub/icon.svg 512 $desk/icon.png
png $pub/icon.svg 256 $desk/128x128@2x.png
png $pub/icon.svg 128 $desk/128x128.png
# 32 px is a tab's or a panel's size: the favicon's larger aperture.
png $pub/favicon.svg 32 $desk/32x32.png
# The website uses the same favicon and home-screen icon.
cp $pub/favicon.svg site/public/favicon.svg
cp $pub/apple-touch-icon.png site/public/apple-touch-icon.png
echo "icons written"
