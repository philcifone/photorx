# photoRx status

Where things stand, kept current by the agent at the end of every block of
work. Newest first. Synced two-way with the Obsidian vault
(`tech-docs/projects/photoraxia/claude-docs/`): edit it there or here.

Updated 2026-12-22.

## Released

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

## Waiting on Phil

- **Release 0.17.1**: merge `glitchrx-0.11.2-back` first, then say
  "release 0.17.1" here.
- **glitchRx 0.11.2, the depth**: the prompt was given 2026-12-22 and runs
  in glitchRx's own session. Its engineering is 0.11.3 (ROADMAP, "To bring
  to glitchRx").
- ScanRx still has its own copy of `depth.css`, the same as `rx-ui`
  0.1.1's: import `rx-ui/depth.css` there when next working in it.
- photoRx's desktop crop keeps the panel's column, empty, where glitchRx
  shrinks it to nothing: your call whether to match.
- The `systemctl` Status line shows once a package with the new unit is
  installed.

## In progress

- **Branch `glitchrx-0.11.2-back`**, green, waiting for the word to merge:
  no page reload on a phone when a folder or photo opens; edit mode as
  glitchRx's, on `rx-ui` 0.2.2's components; scrolling areas are wells, and
  the Raw toolbox's header stays put; the depth on the site.
- **0.17.1, the family's depth**, is on `main`, not
  released: `rx-ui` 0.1.1 pinned, gate green. It is cut when Phil says
  (the release runbook).

## Usability Issues found in regular use
- Scrolling further in a large directory that’s loading still seems to load from the top? Can we like restart loading for images in viewport?

## Next up

- **0.17.2:** first, the two-windows bug (closing one window stops the
  server under the other; ROADMAP, "Two windows on one server"), fixed as
  ScanRx did; glitchRx fixes its own in 0.11.3. Then glitchRx 0.11.3
  builds the engineering work (surviving bad files, logs, the release
  check, fuzzing); photoRx copies it, adds its own migrations safety, and
  cuts 0.17.2.

Later, no order:

- Linear output from `rx-raw`, for scanRx (ROADMAP, "From scanRx").
- The black and white group: three tools, brief and options round first
  (ROADMAP).
- Import a shoot or a card (ROADMAP, Later).
- Several photos in one window, with glitchRx: single-instance plugin
  first (ROADMAP, Later).

## Open questions

- Versioning rule: Phil leaned toward patch for tweaks and small features,
  minor for big features and any format change. Not yet written into
  either CLAUDE.md.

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
5. `just check`, commit `chore(release): X.Y.Z`. When Phil asks: merge as
   `Merge branch 'release-X.Y.Z': photoRx X.Y.Z` and tag the merge
   `git tag -a vX.Y.Z -m "photoRx X.Y.Z"` (Phil tags unless he asks).
   Pushing the tag runs `.github/workflows/release.yml` (the GitHub
   Release).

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
