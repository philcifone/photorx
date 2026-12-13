# photoRx status

Where things stand, kept current by the agent at the end of every block of
work. Newest first. Synced two-way with the Obsidian vault
(`tech-docs/projects/photoraxia/claude-docs/`): edit it there or here.

Updated 2026-12-09.

## Released

- **0.15.2** (2026-12-09), tagged and pushed. Open a `.phrx` from the
  desktop by double-click (D-86), Save over for any project, camera info
  in JPEG, PNG, TIFF and DNG exports, one **Include location** switch for
  every format, off by default (D-87), the default peek (D-85), rail and
  held-step scroll fixes, the Mac icon.
- **Your desktop (prod) runs 0.15.2**, installed with pacman from
  `~/aur/photorx` on 2026-12-09; the Keep running service was restarted
  onto it. `.phrx` files open in photoRx from the file manager.
- The old Arch LXC runs an older version and is retiring.

## Waiting on Phil

- **Quit and reopen the photoRx window (DONE 2026-12-10 00:30)** on the desktop: it is still the
  0.15.1 program in memory (the package under it is 0.15.2).
- **On the Mac: (DONE 2026-12-10 00:30)**

  ```bash
  # Get the 0.15.2 code.
  cd ~/coding/photoraxia
  git pull

  # Build photoRx.app and its .dmg.
  just mac-app
  ```

  Then double-click a `.phrx` with the app closed, and again with it open.
  The Mac-only code compiles (checked from Linux, 2026-12-09); only the
  double-click itself is untested. (DONE 2026-12-10 00:33)

## In progress

- Nothing on a branch.

## Next up (no order)

- The black and white group: three tools, brief and options round first
  (ROADMAP).
- Import a shoot or a card (ROADMAP, Later).
- PWA blur on iPhone: a gray band under the status bar to try (ROADMAP,
  Later).
- Several photos in one window, with glitchRx: single-instance plugin
  first (ROADMAP, Later).
- shift click a batch selected image in the grid to deselect while in the “shift clicking to select” mode. you know what I mean?
- The film strip at the bottom of the image while editing on desktop should be toggleable on and off with a handle-like button in the top center with a chevron indicator.
- Version tag bar in the bottom bar like glitchrx, add image size 
- The version in `systemctl --user status photorx`, from the next release
  on (no branch yet; glitchRx's STATUS has the same item). Way: the
  server sends systemd a status line, `STATUS=photoRx 0.15.3, serving
  `<library>` (sd_notify, `Type=notify` in the unit), which shows as a
  `Status:` line and is the running process's own version. Not the
  unit's Description: that is the installed package, wrong when the
  server was not restarted after an upgrade. Send it again after a
  restart in place. Until then, by hand: `photorx --version` is the
  installed binary; `ls -l /proc/$(pgrep -f 'photorx serve')/exe`
  showing `(deleted)` means the running server predates the upgrade.
- **Groups and merging steps, from glitchRx** (its 0.10.0 builds them
  first in glitchrx-core): select steps in edit mode and group them (one
  switch, mask, opacity), and merge ("smush" in glitchRx) the steps above
  a point into one picture, optionally keeping them in the `.phrx`. The
  options round, shared by both apps, is
  `docs/options/2026-12-11-groups-and-smush.html`; photoRx takes the
  result with the glitchrx-core pin, then edit mode's bar. The word is
  smush here too (Phil, 2026-12-12), unless it feels wrong in photoRx's
  GUI: the GUI's word can change alone, the file's and code's stay.
- **0.15.3 with glitchRx 0.10.0** (a point release, alongside it): the
  pin moved to `v0.10.0`, the export dialog's X, and `.glrx` originals
  up to 1 GB (glitchRx now opens 500 MB TIFFs). Brief:
  `docs/briefs/glitchrx-0.10.0-pin.md`.
- **The editor's export dialog closes with an X**, not a check, as
  glitchRx 0.10.0 (Phil, 2026-12-12): a check reads as save, and closing
  saves nothing. `web/src/editor/components/ExportDialog.svelte`, the
  close button: lucide `x`, title and label "Close".
- 

## Open questions

- Versioning rule: Phil leaned toward patch for tweaks and small features,
  minor for big features and any format change. Not yet written into
  either CLAUDE.md.

## Release runbook: the release branch (agent)

On `release-X.Y.Z`, cut from `main`:

1. Write the CHANGELOG section for the version from the merges since the
   last release; update the README and the site where they change.
2. Bump the version in `Cargo.toml` (every crate takes it from the
   workspace; then `cargo update --workspace --offline`),
   `crates/photorx-desktop/tauri.conf.json`, `web/package.json` and
   `web/package-lock.json` (two places).
3. Move the version's plan from `ROADMAP.md` to
   `docs/archive/build-plans.md`; open items stay under "Left from
   shipped releases".
4. `just check`, commit `chore(release): X.Y.Z`. When Phil asks: merge as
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
