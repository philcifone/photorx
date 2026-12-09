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
# macOS: Apple's icon grid, an 824 px tile on a 1024 px canvas (80 %),
# corners about 22 % of the tile. icon.svg is full bleed (the OS rounds
# the corners on iOS), and on a Mac a full-bleed icon is shown larger than
# its neighbours, on a grey plate. So the tile is redrawn rounded and
# inset, and the artwork after it scaled with the tile; icns.py (from
# glitchRx) packs the sizes into icon.icns, on any system.
mac=$(sed -e 's|<rect width="512" height="512" fill="\(#[0-9a-f]*\)"/>|<rect x="50" y="50" width="412" height="412" rx="92" fill="\1"/><g transform="translate(50 50) scale(0.8047)">|' \
  -e 's|</svg>|</g></svg>|' $pub/icon.svg)
tmp=$(mktemp -d)
for size in 32 64 128 256 512 1024; do
  echo "$mac" | rsvg-convert -w $size -h $size -o "$tmp/$size.png"
done
python3 scripts/icns.py "$desk/icon.icns" \
  32="$tmp/32.png" 64="$tmp/64.png" 128="$tmp/128.png" \
  256="$tmp/256.png" 512="$tmp/512.png" 1024="$tmp/1024.png"
rm -r "$tmp"
echo "icons written"
