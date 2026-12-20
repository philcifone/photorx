# photoRx status

Where things stand, kept current by the agent at the end of every block of
work. Newest first. Synced two-way with the Obsidian vault
(`tech-docs/projects/photoraxia/claude-docs/`): edit it there or here.

Updated 2026-12-19.

## Released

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
- **Your desktop (prod) runs 0.16.0**, installed with pacman from
  `~/aur/photorx` on 2026-12-13; the Keep running service runs it.
  `.phrx` files open in photoRx from the file manager.
- The old Arch LXC runs an older version and is retiring.

## Waiting on Phil

- Check the zoom prefetch on the phone (branch `zoom-prefetch`, branch
  server 7980). `github.com/philcifone/rx-ui` exists (made by Phil, empty,
  set as `origin` locally); say when to push it and tag `v0.1.0`. The
  branch merges only with that tag pinned.
- Paste the glitchRx prompt (given 2026-12-19) into the glitchRx
  conversation, and bring back the tag it makes for the tabs.
- The `systemctl` Status line shows once a package with the new unit is
  installed.

## In progress

- **0.17.0** (ROADMAP). Merged: opening `.snrx`, quarter turns, the
  Toolbox heading, the fixed top bar (the PWA blur), the small items
  (the bottom bar as glitchRx's) and the add tab on the desktop
  (2026-12-19). The tabs are decided
  (`docs/options/2026-12-19-tabs.html`) and handed to glitchRx, which
  builds them and tags a release; photoRx then takes the pin and builds
  its fields.
- **Zoom prefetch and `rx-ui`** (branch `zoom-prefetch`, brief
  `docs/briefs/zoom-prefetch.md`): built, gate green. `rx-ui` is a local
  repo at `~/coding/rx-ui` (one commit, not on GitHub); photoRx links it
  by path until it is tagged.

## Usability Issues found in regular use
- Scrolling further in a large directory that’s loading still seems to load from the top? Can we like restart loading for images in viewport?

## Next up

- **0.17.0, in ROADMAP's order:** once glitchRx tags the tabs, take
  the pin and build photoRx's tabs (the brief's decided shape); the
  engineering work last (perhaps glitchRx first). The release check run
  by hand on 2026-12-15 (a clean `git archive` of `main`, `npm ci`, the
  PKGBUILD's `cargo test --frozen --release`) passed with no raw
  fixtures.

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
   README) and pin the tag (`npm install -D github:philcifone/rx-ui#vX.Y.Z`); the gate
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
