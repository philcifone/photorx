# Command runner recipes (https://github.com/casey/just).

# The gate: format, lints (warnings denied), tests, then the web checks.
check:
    cargo fmt --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    if [ -d web/node_modules ]; then cd web && npm run check && npm test; fi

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
    target/release/photorx serve --root {{library}} --data ./data --host 0.0.0.0 --token-file data/token

# Frontend hot-reload server on :5174 (0.0.0.0); needs `photorx serve` on :7979.
web-dev:
    cd web && npm run dev

# A big test library in target/big-library (~170k folders, ~590k photos,
# about 0.7 GB: the photos are hard links to a few tiny images).
big-library scale="1.0":
    scripts/big-library.py --scale {{scale}} --force

# Time scans and responsiveness against the big library (its own port and data).
bench: build-all
    scripts/bench-scan.py

# Download the raw fixtures rx-raw's tests use (CC0, raw.pixls.us; about
# 68 MB, gitignored; see crates/rx-raw/fixtures/README.md).
fixtures:
    #!/usr/bin/env bash
    set -euo pipefail
    cd crates/rx-raw/fixtures
    get() {
        [ -f "$2" ] && echo "$3  $2" | sha256sum --check --status && return
        curl -fsSL -o "$2.part" "$1"
        echo "$3  $2.part" | sha256sum --check --quiet
        mv "$2.part" "$2"
    }
    get "https://raw.pixls.us/data/Fujifilm/X100V/DSCF0734.RAF" DSCF0734.RAF 48f2055ab497c687347eee84103d4f48deb016fff711d2810eaf1317e506f621
    get "https://raw.pixls.us/data/Canon/EOS%206D/EOS_6D_RAW.CR2" EOS_6D_RAW.CR2 360842779d08fe4805b4a2fe4979f06fdc6da982c85c3acb181f25bcf4c9f536
    get "https://raw.pixls.us/data/Google/Pixel%203a/IMG_20190918_164153.dng" IMG_20190918_164153.dng 78c7bec867f3f739d43df6f027fad36ead73502d062570ce6ca14f59cdc4a0dd
    echo "fixtures ready"
