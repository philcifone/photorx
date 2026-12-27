# photoRx status

Where things stand, kept current by the agent at the end of every block of
work. Newest first. Synced two-way with the Obsidian vault
(`tech-docs/projects/photoraxia/claude-docs/`): edit it there or here.

Updated 2026-12-26.

## Released

- **0.17.1** (2026-12-22), tagged and pushed: the family's depth, one
  folder list and window head, edit mode as glitchRx's (`rx-ui` 0.2.2),
  scrolling areas as wells, the Raw toolbox's fixed header, no page reload
  on a phone.
- **0.17.0** (2026-12-19), tagged, pushed, GitHub Release up: opening scanRx's `.snrx`,
  quarter turns (Crop, culling, smushed), tabs that keep their own
  settings (glitchrx-core `v0.11.0`), the zoom prefetch (`rx-ui`
  v0.1.0), the add tab on the desktop, the fixed top bar, the Toolbox
  heading, the bottom bar as glitchRx's, the `systemctl` Status line.
  The first `v0.17.0` tag's build failed (npm 12 refused the `rx-ui`
  git pin); fixed (the tag's tarball and `web/.npmrc`), and the tag
  moved to the fix (Phil, 2026-12-19).
- **0.16.0** (2026-12-13), tagged and pushed: groups of steps and smush,
  from glitchRx 0.10.0; projects with a smush are version 3.
- **0.15.3** (2026-12-12), tagged and pushed, alongside glitchRx 0.10.0:
  glitchrx-core `v0.10.0`, the export dialog's X, `.glrx` originals up
  to 1 GB.
- **0.15.2** (2026-12-09), tagged and pushed. Open a `.phrx` from the
  desktop by double-click (D-86), Save over for any project, camera info
  in JPEG, PNG, TIFF and DNG exports, one **Include location** switch for
  every format, off by default (D-87), the default peek (D-85), rail and
  held-step scroll fixes, the Mac icon.
- **Your desktop (prod) runs 0.17.0**, installed with pacman from
  `~/aur/photorx`; the Keep running service runs it.
  `.phrx` files open in photoRx from the file manager.
- The old Arch LXC runs an older version and is retiring.

## UI lock

**On: bugs only until 0.18.0 is out,** in photoRx and glitchRx (0.12.0
there). Phil's own boundary, and he asked to be held to it. A new UI idea
before then: say the lock is on, put it under Later in ROADMAP, and go back to
the release. Only Phil lifts it, by saying so outright.

## Waiting on Phil

- **The site and README with his photos:** on the branch `site-photos`, to look
  at before it is merged into `release-0.18.0`. Bursts and RAW and JPEG pairs
  are left out of both on purpose.
- **glitchRx 0.12.0 on GitHub** (with rx-ui 0.8.4, which is out): then
  photoRx's `glitchrx-core` pin moves to its tag.
- **The Channel mixer's icon:** a blender for now.
- **On the desktop, in a narrow panel:** the add bar's row moves under the mouse.
- **Black and white:** round two waits on `bw-options`, until Phil comes back to it.
- **On the phone, from the home-screen app:** the crop screen fills the
  screen, with the frame's top handles clear of the status bar and Crop clear
  of the home bar; Draw lines in Perspective lands under the finger.
- **After pushing `main`:** delete the two old 5 GB caches (`gh cache
  list`), which nothing uses any more.
- **glitchRx's `rx-raw` pin** moves from `v0.14.0` to `v0.18.0` once that is
  tagged: it is the first tag with the rawler memory fix (`vendor/rawler`).
- **glitchRx's CI** skips `CHANGELOG.md`, which its site's What's new page is
  built from: add it to the paths in its `check.yml`, as here.
- **Install 0.17.1 on the desktop** (it has 0.17.0): the package runbook
  below, once the GitHub Release is up.
- **glitchRx 0.11.2** is released from its own session. Its engineering is
  0.11.3 (ROADMAP, "To bring to glitchRx").
- ScanRx still has its own copy of `depth.css`, without the wells: Phil has
  the prompt that moves it onto `rx-ui` 0.2.2.
- photoRx's desktop crop keeps the panel's column, empty, where glitchRx
  shrinks it to nothing: your call whether to match.
- The `systemctl` Status line shows once a package with the new unit is
  installed.

## In progress

**0.18.0** is on the branch `release-0.18.0`: versions, CHANGELOG, README and
guide done. What it holds is in the CHANGELOG. In this order:

1. glitchRx `v0.12.0` is tagged and pushed (its session, and Phil).
2. Agent: move the `glitchrx-core` pin in `crates/photorx/Cargo.toml` from
   `core-v0.12.0-alpha.2` to `v0.12.0`; `just check`, `just package-check`,
   `just release-check`; correct the CHANGELOG's date.
   Add a test to `edit/steps.rs` that a setlist with pixelsort's
   `order = "descending"` opens and survives `write`: the alpha refuses it
   ("expected a sequence"), `v0.12.0` does not. Tried on glitchRx's
   `release-0.12.0` branch: every test passes there. A CHANGELOG line is only
   needed if 0.17.1 (core `v0.11.0`) refused such a project, which it did not.
3. Phil: merge, push `main`, wait for CI, the trial release build, then tag
   (the runbook below).

Checked on 2026-12-26: the gate and the package build pass on the release
branch; the tests pass on glitchRx `main`'s core; edits made in the installed
0.17.0 export pixel for pixel the same at full size.

Black and white, now in 0.19.0, is on the branch `bw-options` (worktree
`~/coding/photoraxia-bw`): a brief and two rounds of an options page. Round two
(`docs/options/black-and-white-2/`) waits for Phil's picks.

## Next up

- **0.19.0:** one mask tool first, then importing a card, and black and white; then several
  photos in one window. Importing a card starts with a brief and an options
  round.

Later, no order:

- Linear output from `rx-raw`, for scanRx (ROADMAP, "From scanRx").

## Open questions

- None.

## Release runbook: the release branch (agent)

On `release-X.Y.Z`, cut from `main`:

1. Write the CHANGELOG section for the version from the merges since the
   last release; update the README and the site where they change.
2. If `web/package.json` links `rx-ui` by path, tag `rx-ui` (its
   README) and pin the tag's tarball (`npm install -D
   https://github.com/philcifone/rx-ui/archive/refs/tags/vX.Y.Z.tar.gz`;
   npm refuses a git dependency, and takes a URL one only because
   `web/.npmrc` says `allow-remote=root`); the gate
   warns until then.
3. Bump the version in `Cargo.toml` (every crate takes it from the
   workspace; then `cargo update --workspace --offline`),
   `crates/photorx-desktop/tauri.conf.json`, `web/package.json` and
   `web/package-lock.json` (two places).
4. Move the version's plan from `ROADMAP.md` to
   `docs/archive/build-plans.md`; open items stay under "Left from
   shipped releases".
5. `just check`, commit `chore(release): X.Y.Z`, then `just package-check`
   (it checks what is committed). When Phil asks: merge as
   `Merge branch 'release-X.Y.Z': photoRx X.Y.Z`. Do not tag yet.
6. A tag never moves once pushed, so prove the commit first. Phil, on `main`:

   ```bash
   git push origin main

   # The release build, without publishing: what failed for 0.17.0.
   gh workflow run release.yml --ref main

   # When both runs are done: all ok, or do not tag.
   just release-check

   # It prints these when they are safe.
   git tag -a vX.Y.Z -m "photoRx X.Y.Z"
   git push origin vX.Y.Z
   ```

   Pushing the tag runs `.github/workflows/release.yml` (the GitHub
   Release). If something is wrong after that, release X.Y.Z+1.

## Release runbook: the desktop package (Phil)

After you push a tag and the GitHub Release is up. Nothing goes to the
AUR: new-account registration is closed, so `~/aur/photorx` is a local
package build folder that pacman installs from.

```bash
# Once, ever: if an old ~/.local install exists, remove it (its launcher
# hides the package's). Lists nothing = skip this.
ls ~/.local/bin/photorx-desktop
cd ~/coding/photoraxia
just uninstall-desktop

# Every release.
cd ~/coding/photoraxia

# Update the PKGBUILD and copy it to ~/aur/photorx.
just aur X.Y.Z

cd ~/aur/photorx

# Build and install with pacman.
makepkg -si

# Run the new server under Keep running, then quit and reopen the app.
systemctl --user restart photorx.service

cd ~/coding/photoraxia

# Commit the updated PKGBUILD.
git add packaging/aur/PKGBUILD
git commit -m "chore(aur): X.Y.Z"
```
