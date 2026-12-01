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
    target/release/photorx serve --library {{library}} --data ./data --host 0.0.0.0 --token-file data/token

# Frontend hot-reload server on :5174 (0.0.0.0); needs `photorx serve` on :7979.
web-dev:
    cd web && npm run dev
