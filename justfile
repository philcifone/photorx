# Command runner recipes (https://github.com/casey/just).

# The gate: format, lints (warnings denied), tests, audit, then the web
# and site checks. Quiet: one line per step; `VERBOSE=1 just check` for all.
check:
    scripts/check.sh

# Build and test HEAD the way the package does, before tagging a release.
package-check:
    scripts/package-check.sh

# Whether this commit can be tagged: versions, CHANGELOG, pins, and after the
# push, CI and a trial release build. Changes nothing.
release-check:
    scripts/release-check.sh

# Feed one file reader mangled files for some minutes, on one core at the
# lowest priority: `just fuzz raw 15`. Needs nightly Rust and cargo-fuzz.
fuzz target minutes="15":
    scripts/fuzz.sh {{target}} {{minutes}}

# Whether the top bar's tabs and drawers are over every page, on a phone and a
# desktop. Needs a server on a test library, PHOTORX_URL and PHOTORX_TOKEN for
# it, and CHROME, a Chromium to drive.
layers:
    node site/scripts/layers.mjs

# Build the web GUI (web/dist), which the next cargo build embeds.
web:
    cd web && npm ci && npm run build

# Release binary (target/release/photorx).
build:
    cargo build --release

# Release binary with the web GUI embedded.
build-all: web build

# Serve a library on the LAN with a token kept in ./data/token, so the
# address stays the same across restarts. Data goes to ./data.
serve library="~/Pictures": build-all
    mkdir -p data
    [ -s data/token ] || (head -c 16 /dev/urandom | od -An -tx1 | tr -d ' \n' > data/token && chmod 600 data/token)
    target/release/photorx serve --root {{library}} --data ./data --host 0.0.0.0 --port 7979 --token-file data/token

# Run the desktop app (debug build) on a data folder; prints its internal
# server URL. Default: ./data, as `just serve`.
desktop data="./data": web
    cargo build -p photorx -p photorx-desktop
    PHOTORX_BIN=target/debug/photorx target/debug/photorx-desktop --data {{data}}

# Remake the icon PNGs from web/public/icon.svg and favicon.svg.
icons:
    scripts/icons.sh

# After a release: the AUR package set to it, ready to push (scripts/aur.sh).
aur version:
    scripts/aur.sh {{version}}

# Build the desktop app and install it for this user (~/.local);
# `just uninstall-desktop` removes it. As glitchRx's.
install-desktop:
    scripts/install-desktop.sh

uninstall-desktop:
    scripts/install-desktop.sh --remove

# On a Mac: photoRx.app and its .dmg, server inside (setup: docs/macos.md).
mac-app:
    scripts/mac-app.sh

# Frontend hot-reload server on :5174 (0.0.0.0); needs `photorx serve` on :7979.
web-dev:
    cd web && npm run dev

# Install and build the docs and tour site (site/dist, plain static files;
# docs/briefs/site.md). As glitchRx's.
site:
    cd site && npm ci && npm run build

# Build the site and copy it to the server that hosts it. The destination
# comes from SITE_DEST, for example
# `export SITE_DEST=deploy@photorx-site:/srv/photorx-site/`.
site-deploy: site
    test -n "${SITE_DEST:-}" || { echo "set SITE_DEST (user@host:/path/)"; exit 1; }
    rsync -a --delete --info=stats1 site/dist/ "$SITE_DEST"

# The site's dev server with hot reload, on :4341 (0.0.0.0; glitchRx's
# site takes 4340).
site-dev:
    cd site && npm run dev

# Remake the site's screenshots: the demo library (copies of Phil's photos,
# from DEMO), a photoRx on it on :7981 with its own data, then a headless
# browser (CHROME=path to a Chromium). See site/README.md.
site-shots: build-all
    #!/usr/bin/env bash
    set -euo pipefail
    [ -n "${CHROME:-}" ] || { echo "set CHROME to a Chromium or Chrome binary"; exit 1; }
    python3 site/scripts/demo-library.py "${DEMO:-$HOME/Pictures/phrx-demo}" site/demo/photos
    rm -rf site/demo/data && mkdir -p site/demo/data
    export PHOTORX_TOKEN="$(head -c 16 /dev/urandom | od -An -tx1 | tr -d ' \n')"
    target/release/photorx serve --root site/demo/photos --data site/demo/data --host 127.0.0.1 --port 7981 &
    server=$!
    trap 'kill $server' EXIT
    until curl -fsS -o /dev/null -b "photorx_token=$PHOTORX_TOKEN" http://127.0.0.1:7981/api/status; do sleep 0.3; done
    # The first scan, done before marking.
    until curl -fsS -b "photorx_token=$PHOTORX_TOKEN" http://127.0.0.1:7981/api/status | grep -q '"scanning":false'; do sleep 0.3; done
    cd site && node scripts/screenshots.mjs

# A big test library in target/big-library (~170k folders, ~590k photos,
# about 0.7 GB: the photos are hard links to a few tiny images).
big-library scale="1.0":
    scripts/big-library.py --scale {{scale}} --force

# Time scans and responsiveness against the big library (its own port and data).
bench: build-all
    scripts/bench-scan.py

# Download the raw fixtures rx-raw's tests use (CC0, about 68 MB, gitignored;
# see crates/rx-raw/fixtures/README.md). They come from this repository's own
# "fixtures-1" release, so a build needs no other site to be up.
fixtures:
    #!/usr/bin/env bash
    set -euo pipefail
    cd crates/rx-raw/fixtures
    from=https://github.com/philcifone/photorx/releases/download/fixtures-1
    get() {
        [ -f "$2" ] && echo "$3  $2" | sha256sum --check --status && return
        curl -fsSL --connect-timeout 20 --retry 3 -o "$2.part" "$1"
        echo "$3  $2.part" | sha256sum --check --quiet
        mv "$2.part" "$2"
    }
    get "$from/DSCF0734.RAF" DSCF0734.RAF 48f2055ab497c687347eee84103d4f48deb016fff711d2810eaf1317e506f621
    get "$from/EOS_6D_RAW.CR2" EOS_6D_RAW.CR2 360842779d08fe4805b4a2fe4979f06fdc6da982c85c3acb181f25bcf4c9f536
    get "$from/IMG_20190918_164153.dng" IMG_20190918_164153.dng 78c7bec867f3f739d43df6f027fad36ead73502d062570ce6ca14f59cdc4a0dd
    echo "fixtures ready"
