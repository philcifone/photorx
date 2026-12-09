# photoRx on macOS

Building and running photoRx on a Mac (Apple Silicon), and the decisions
still open. Kept in step with glitchRx's `docs/macos.md`, which this
follows section by section; the differences are marked **photoRx**. First
built on a Mac on 2026-12-07 (`just check`, then the app); the rest comes
from reading the code.

The AUR package and `makepkg` (0.15.0) are Arch Linux's. On a Mac,
photoRx is built from source, as below.

## 0. Only the server

`photorx serve` needs no window, and nothing in it is Linux-only that
macOS lacks (it uses POSIX calls: `statvfs`, `localtime_r`, `exec` for its
restart). Built with the steps in sections 1 and 2:

    just build-all
    target/release/photorx serve --root ~/Pictures --host 0.0.0.0

and opened from any browser on the network at port 4242. Starting it at
login is a **launchd** job (a `~/Library/LaunchAgents/*.plist`), macOS's
counterpart of the systemd user unit the Linux package ships; to be
written when someone runs photoRx this way.

## 1. One-time setup

1. **Apple's command line tools** (compiler, linker, `iconutil`). Full
   Xcode is not needed:

       xcode-select --install

2. **Homebrew** (https://brew.sh), then the tools:

       brew install node just cmake meson ninja

   **photoRx:** on a Mac, two C libraries are built from source and linked
   into photoRx, so the app needs nothing from Homebrew to run, on your
   Mac or another: libjpeg-turbo (JPEG, with `cmake`) and dav1d (AVIF,
   with `meson` and `ninja`; `just mac-app` asks for it). Linux keeps the
   system's libraries. SQLite is built in the same way (`rusqlite`'s `bundled`).

3. **Rust** via rustup (https://rustup.rs). It reads
   `rust-toolchain.toml` and fetches the Rust version photoRx is checked
   with; the target is `aarch64-apple-darwin`.

4. **Tauri's CLI**, which turns the binary into a `.app` and a `.dmg`:

       cargo install tauri-cli --version "^2" --locked

## 2. Check that it builds

    git clone https://github.com/philcifone/photorx.git && cd photorx
    just web            # builds web/dist, which the server embeds
    just check          # the gate, desktop crate included
    just desktop        # runs a debug build in a window

**photoRx:** Linux stops the server when the app dies
(`prctl(PR_SET_PDEATHSIG)`); macOS lacks that, so there the server checks
each second that its parent is still the app and stops itself if not
(`PHOTORX_PARENT`, 0.15.0). `just check` passed on a Mac on 2026-12-07.

## 3. Icon

macOS wants one `icon.icns` holding every size, and it is committed
(`crates/photorx-desktop/icons/icon.icns`, listed in `bundle.icon`).
`just icons` makes it, on any system: `scripts/icns.py` (copied from
glitchRx) packs PNGs into the `.icns`, and the macOS block at the end of
`scripts/icons.sh` renders them on Apple's grid, a rounded tile of 824 px
on a 1024 px canvas, the artwork scaled with it.

An earlier version of this page said the icon already sat inside its tile
with a margin. It does not: `web/public/icon.svg` is full bleed (the PWA
and iOS round it themselves), and a full-bleed icon shows larger than its
neighbours on a Mac, on a grey plate. Not yet seen on a Mac since the fix
(glitchRx's, from its first Mac build).

## 4. Build the app

One command, from the repository folder:

    just mac-app

**photoRx: the server goes inside the app.** The window runs `photorx
serve` as a separate program (because photoRx restarts itself in place
when the library changes), and looks for it beside its own binary. In a
`.app` that is `photoRx.app/Contents/MacOS/`, which Tauri fills from
`bundle.externalBin` (a "sidecar"). Without it the app opens and says
`cannot run photorx: No such file or directory`. `scripts/mac-app.sh`
does these steps:

1. Builds the web GUI and the server (`cargo build --release -p photorx`).
2. Copies the server where Tauri expects a sidecar, named with the
   target: `crates/photorx-desktop/binaries/photorx-aarch64-apple-darwin`
   (gitignored).
3. Runs `cargo tauri build --bundles app,dmg` with `externalBin` (and
   bundling switched on) given through `--config`, not written into
   `tauri.conf.json`: Tauri wants a sidecar for whatever machine builds,
   and the Linux builds have none. The bundler drops the target from the
   name, so the app finds `Contents/MacOS/photorx`.

Results, under `target/release/bundle/macos/`:

- `photoRx.app`: drag it into `/Applications`, replacing an older copy.
- `photoRx_X.Y.Z_aarch64.zip`: the app zipped (with `ditto`, which keeps
  its signature), to send to someone. They double-click it and drag the
  app to Applications; section 5 covers the first opening.

No `.dmg`: Tauri's disk image has Finder arrange its window by
AppleScript, which timed out on the first try (`AppleEvent timed out
(-1712)`; it does when Terminal is not allowed to control Finder, or over
SSH). `cargo tauri build --bundles app,dmg` still makes one where Finder
cooperates.

## 5. Opening it: Gatekeeper and signing

Every Apple Silicon binary must carry a signature; the build gives it a
free "ad-hoc" one automatically, the sidecar included. That is enough
for your own Mac:

- An app you built yourself runs as is.
- A copy that arrived by AirDrop, a download or a USB stick is
  "quarantined", and macOS refuses it ("cannot be opened" or "damaged").
  Clear the flag once:

      xattr -dr com.apple.quarantine /Applications/photoRx.app

  or try to open it once, then go to System Settings, Privacy and
  Security, and click **Open Anyway** beside the message about photoRx.
  (Before macOS 15, right-click and Open also worked; Sequoia removed
  that.)

Proper signing only matters for giving the app to other people:

1. Join the Apple Developer Program (99 USD a year).
2. Create a "Developer ID Application" certificate in Xcode or on the
   developer site; it lands in the Keychain.
3. Set `bundle.macOS.signingIdentity` in `tauri.conf.json` to its name.
4. For notarization (Apple scans the app so Gatekeeper opens it without
   warnings), set `APPLE_ID`, `APPLE_PASSWORD` (an app-specific password)
   and `APPLE_TEAM_ID` in the environment; `cargo tauri build` then signs,
   submits and staples the result itself, sidecar and all.

## 6. Decisions and checks for that session

- **The data folder: decided, stays as it is** (Phil, 2026-12-07; SPEC
  D-84, glitchRx's D-107). `~/.local/share/photorx` (`$XDG_DATA_HOME`
  when set) on a Mac too, not `~/Library/Application Support`: the Mac
  app already runs that way, so nothing moves, and one set of paths serves
  every system. `--data` still chooses another.
- **C libraries linked in.** On a Mac (2026-12-07): libjpeg-turbo by the
  `cmake` feature in `crates/photorx/Cargo.toml`, dav1d by
  `SYSTEM_DEPS_DAV1D_BUILD_INTERNAL=always` in `scripts/mac-app.sh`, so
  the app can be handed to another Mac. `just mac-app` stops if any binary in the app
  loads a library from outside macOS (`otool -L`).
- **Intel Macs.** Only if someone needs it: `rustup target add
  x86_64-apple-darwin` and `--target universal-apple-darwin`, with a
  libjpeg-turbo for both architectures (another reason for the static
  build), and a universal sidecar.
- **Keep running and Open to other devices (0.15.0).** On Linux, Keep
  running is a systemd user unit. On a Mac it would be a launchd
  LaunchAgent the app writes and loads (`launchctl bootstrap gui/$UID`);
  until then the switch is hidden there.
- **Title bar.** The default is a normal macOS title bar above photoRx's
  top bar. Tauri can overlay the traffic-light buttons onto the page
  (`titleBarStyle: "Overlay"`); the name tab would then need a left
  inset for them.
- **Menus and shortcuts.** Tauri gives a Mac app the standard menu bar
  (Quit, Edit with copy and paste). The keys already take Cmd as well as
  Ctrl for undo; check that the Edit menu's own Undo does not swallow
  Cmd+Z before the page sees it.
- **Folders.** The first library choice opens the system folder dialog;
  `~/Pictures` triggers macOS's "allow access to Pictures" prompt, and
  a library on another volume its own prompt. Watching the library for
  changes uses FSEvents there (the `notify` crate), not inotify.
- **Downloads.** The desktop app saves to `~/Downloads` (D-74), which
  every Mac has.
