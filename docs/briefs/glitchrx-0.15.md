# For glitchRx: its half of 0.15.0

Written in photoRx's session, for glitchRx's next one, which owns its code.
photoRx's brief is `docs/briefs/release-0.15.0.md` (decided 2026-12-07,
options page `docs/options/2026-12-07-release-0.15.0.html`). Each item
below lands in photoRx first; copy it, keeping the files, names and steps
the same apart from the app's name.

## Now

- **Default port 2323** (Phil, 2026-12-07; was 7878). Development keeps
  7878, given by hand. Update the README, the site's install and hosting
  guides, `docs/hosting.md`, and the decision that set 7878. A CHANGELOG
  line telling users to update bookmarks. photoRx did the same (4242,
  its D-15).

## As photoRx's slices land (filled in as they do)

- **A toolchain pin first**: `rust-toolchain.toml` with the Rust glitchRx
  is checked with, and CI installing `rustup` (not Arch's `rust`) so it
  is honored. photoRx's first CI run failed without it: Arch's Rust 1.100
  brought a clippy lint (`chunks_exact_to_as_chunks`) that 1.91 does not
  have. glitchRx's pixel code will meet the same lint.
- **`options=(!lto)`** in the PKGBUILD: makepkg's LTO turns the C inside
  (SQLite in photoRx, libjpeg-turbo's wrapper and any `cc` crate) into
  code Rust's linker cannot read.

- Slice 2, `check.yml`.
- Slice 3, `release.yml`. Copy it as photoRx's stands on `main`, with
  one fix its first run needed: a step that writes `$GITHUB_ENV` (the
  version step) runs as root (`shell: bash`), since the build user may not
  write the runner's files. photoRx's test run (Run workflow on `main`)
  then went green in 5.5 minutes, and v0.15.0 published itself.
- `just aur` wants the AUR clone first: `git clone
  https://aur.archlinux.org/glitchrx.git ~/aur/glitchrx` works without an
  account (an empty repository means the name is free). Before
  `makepkg -si`, `just uninstall-desktop`: a `~/.local` launcher entry
  hides the package's.
- Slice 4, `packaging/aur/PKGBUILD` and `just aur`: `glitchrx` and
  `glitchrx-desktop` from one PKGBUILD; `rx-raw` fetched from photoRx's
  tag in `prepare()`; libjpeg-turbo at runtime.
- Slice 5, Keep running and Open to other devices, and the token cookie
  named per port: photoRx's D-83 has the whole design. For glitchRx, whose
  server runs inside the app, it differs in these ways:
  - The cookie: `glitchrx_token_PORT`, still reading the old name.
  - The stable token: a file in the data folder (`token`, mode 600), read
    by `glitchrx serve` when run for the app or its unit.
  - The unit: `glitchrx.service` running `glitchrx serve` with a
    `--desktop`-like mode on 2323. With Keep running on, the app does not
    start its in-process server: it joins the service's (it must check the
    service answers with its secrets, as photoRx's `answers()` does).
    Off: the app serves in-process again. Its desktop key is a cookie, so
    the window's requests carry it already; the switches' endpoints check
    it the same way.
  - Open to other devices restarts the server. In-process, that means
    stopping the axum task and binding again on 0.0.0.0 (or 127.0.0.1), not
    an exec.
  - The app manifest in `build.rs` for its two commands (`keep_running`,
    `set_keep_running`), and `allow-...` in the window's capability.
  - Settings wording and layout as photoRx's (round C's mockup).
  - The PKGBUILD installs `packaging/systemd/glitchrx.service` to
    `/usr/lib/systemd/user`; `release.yml` puts it in the binary tarball;
    `install-desktop.sh --remove` disables and removes a user copy.
  - glitchRx has no `PR_SET_PDEATHSIG` problem (no child process).
- The release steps in CLAUDE.md gain `just aur` after the tag.

## Its macOS guide (`docs/macos.md`)

photoRx now has one of its own (`docs/macos.md`), written to follow
glitchRx's section by section (Phil, 2026-12-07: "make sure they're the
same"). Read side by side, glitchRx's needs:

- A line at the top: the AUR package and `makepkg` are Arch Linux's; on
  a Mac glitchRx builds from source, as the guide says.
- A section 0, **only the server**: `glitchrx serve` from `just
  build-all`, port 2323, and a launchd LaunchAgent as the counterpart of
  the systemd user unit, to write when someone runs it that way.
- Section 1, Rust: rustup follows `rust-toolchain.toml` once glitchRx has
  the pin.
- Section 2: `git clone https://github.com/philcifone/glitchrx.git && cd
  glitchrx` (it says `<repo>` and `glitcharaxia`).
- Section 4: the `.dmg` example says `glitchrx_0.1.0`; write
  `glitchrx_X.Y.Z_aarch64.dmg`.
- Section 6: Keep running on a Mac is a launchd LaunchAgent; hidden there
  until built. And the data folder's default on a Mac, as photoRx's
  section 6 asks.

What photoRx has that glitchRx does not need: the server as a sidecar in
the `.app` (glitchRx serves in-process), and the Linux-only
`PR_SET_PDEATHSIG` guard.

