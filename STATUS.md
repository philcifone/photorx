# photoRx status

Where things stand, kept current by the agent at the end of every block of
work. Newest first. Synced two-way with the Obsidian vault
(`tech-docs/projects/photoraxia/claude-docs/`): edit it there or here.

Updated 2026-12-28.

## Released

- **0.18.0** (2026-12-27), tagged and pushed, GitHub Release up, alongside
  glitchRx 0.12.0. What it holds is in the CHANGELOG.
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
- **Your desktop (prod) runs 0.18.0**, installed with pacman from
  `~/aur/photorx`; the Keep running service runs it.
  `.phrx` files open in photoRx from the file manager.
- The old Arch LXC runs an older version and is retiring.

## Waiting on Phil

- **Toners by eye:** selenium, platinum and cyanotype against real prints.
- **Icons, for now:** film (B&W), a stamp (Print), a flask (Toning), a
  swatch book (Gray Mix), a row of pictures (Looks).
- **The Channel mixer's icon:** a blender for now.
- **On the phone, from the home-screen app:** the crop screen fills the
  screen, with the frame's top handles clear of the status bar and Crop clear
  of the home bar; Draw lines in Perspective lands under the finger.
- **Deploy the site** with `just site-deploy`, once your web server is up.
- **glitchRx's `rx-raw` and `rx-develop` pins** move to `v0.18.0`, now tagged,
  in its 0.13.0: it is the first tag with the rawler memory fix
  (`vendor/rawler`).
- **glitchRx's CI** skips `CHANGELOG.md`, which its site's What's new page is
  built from: add it to the paths in its `check.yml`, as here.
- ScanRx still has its own copy of `depth.css`, without the wells: Phil has
  the prompt that moves it onto `rx-ui` 0.2.2.
- photoRx's desktop crop keeps the panel's column, empty, where glitchRx
  shrinks it to nothing: your call whether to match.

## Watching

- **RUSTSEC-2026-0724** (`zbus` 5, in the Linux desktop app): let through in
  `.cargo/audit.toml`. At each release and block of work, look for a stable
  `tauri-plugin-single-instance` that takes `zbus` 6.9 or later; then update,
  and take out the exception and the CHANGELOG's known issue.

## In progress

**0.19.0** (ROADMAP), in phases: one branch each, `0.19.0-phase-N`, one commit
per feature, so each can be reverted alone. Phil decides when a phase is over,
and merges then.

- ✓ **Phase 1: import and small tools.** Merged, with `rx-ui` 0.9.0 pinned.
- ✓ **Phase 2: one mask tool.** Merged, with `rx-ui` 0.10.0 and `glitchrx-core`
  `v0.12.1` pinned. Not tried: a mask's name with an iPhone's keyboard up, and the
  New token key.

- ✓ **Phase 3: black and white.** Merged: Print, Toning and
  Gray Mix. Not tried: Safari and a real phone.

- ✓ **The desktop editor's bottom bar** as glitchRx's. Merged. Not tried: Safari, or with masks or Raw open.

- ✓ **Phase 4: film looks.** Merged, with `rx-ui` 0.11.0 pinned (a group's tray):
  23 looks in the add tab, saving your own. Not tried: Safari and a real phone.

## Next up

- **Phase 6, text and canvas**, in both apps (`docs/briefs/text-and-canvas.md`): built,
  and waits for Phil: branch `text-canvas` in glitchRx and `rx-ui`, `0.19.0-phase-6`
  here. Not tried: Safari and a real phone. To land it, in this order:
  1. merge and tag `rx-ui` 0.12.0;
  2. glitchRx: pin that tag, merge, tag (`glitchrx-core`); a group's header held for
     Edit mode is still to wire there (`rx-ui` CHANGELOG 0.11.0, `lift`);
  3. here: pin both tags in `Cargo.toml` and `web/package.json`, run the gate, merge.
     Until then the branch does not build from a clean checkout: the links to the
     two branches are uncommitted in the working tree.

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
