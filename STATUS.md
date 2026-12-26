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

**Once the add bar is picked and built, bugs only until 0.18.0 is out,** in
photoRx and glitchRx (0.12.0 there). Phil's own boundary, and he asked to be held to it. A new UI idea before then: say the
lock is on, put it under Later in ROADMAP, and go back to the release. Only
Phil lifts it, by saying so outright.

## Waiting on Phil

- **The add bar's open group, pressed in:** pick one of four on
  `docs/options/add-bar/pressed.html`. Then build it, give it to glitchRx, and
  the lock below is on.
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

Phil is trying 0.18.0 and glitchRx's next for small bugs before their release:
fixes gather on `test-fixes`, tried on 7980.

0.18.0 so far, merged to `main` (not released):

- `raw-look-and-mixer`: the Channel mixer; a richer default raw look, with old
  raw edits rendering to the same bytes.
- `add-bar-and-bare-keys`: five groups in the add tab, its row moved by the
  mouse; Export takes the selection; no cards under the keys above the steps.
- `breadcrumbs`: breadcrumbs in place of the back keys; the folder list folds,
  is resized by its divider and shows the open folder; edited photos carry an
  aperture; one corner for every card.
- `rx-ui-0.2.3`: the pin moved, the copies it replaces gone, the shared
  web pieces marked `RX-UI:`.
- `engineering`: two windows, surviving a panic, migrations. **To try in
  the real app:** open photoRx twice, and double-click a `.phrx` with it
  open. The fuzzing setup and its `raw` target are in too.

- `fuzz-targets`: the rawler memory bug fixed, in our own copy of 0.8.0
  (`vendor/rawler/PHOTORX.md`); a damaged Photoshop file likewise; the other
  four fuzz targets.

- `logs`: the log, and `just package-check`, which passes.
- `fuzz-memory`: the fuzzing script only.

- `glitchrx-fixes`: the smush line, crop ratios on whole pixels, the phone's
  crop screen, the crop key's LED, Secure sign-in cookies.
- `crop-warp`: no more stretched photo after a crop, a turn or an undo.
- `step-key`: a step's on/off switch as a hardware key.
- `ci-speed`: glitchRx's faster CI. Its cache size and time here are known
  only after the first push.
- `bottom-bar`: the editor's bottom bar opens to the photo's details, and the
  grid and the photo view have the same bar. **To try on the phone:** write a
  note with the keyboard up in each (the field should stay above it), and tap
  the chevron, close to the iPhone's home bar.

- `turn-stretch`, `crop-opens`, `grid-catch-up`: no stretched photo after a
  turn, Crop opens on the photo at once with the moving line on top, and the
  thumbnails in view load first.
- `edits-safe`: a saved edit is never lost to a failed save, a page closed
  too soon, a second tab or device, or undoing a turn.
- `small-fixes`: faster editing, step numbers after Unsmush, fewer words, the
  delete animation, and a phone's top bar in edit mode with room for the
  folder's name.
- `phrx-file-wins`: a `.phrx` opens as its file was last saved, in the
  library too.
- `mask-tools`: masks drawn live, on a screen of their own, with views and
  colors; `rx-ui` 0.3.0.
- `raw-toolbox`: the Raw toolbox as cards, opacity and masks always in sight,
  one color for the edit pane, keys whose icon lights, Steps as a title-bar
  card, and the smush line stopping where it starts; `rx-ui` 0.4.0.
- `refine`: Collage's many pieces, cut and moved on its card, Refine edge, and
  icon-only mask keys; `rx-ui` 0.5.0.
- `top-bar`: the phone's name tab with its menu, and the histogram.
- `mask-engine`: glitchRx's new mask engine, fast masks zoomed in, softer
  Lightness.

Merged to `main` on 2026-12-25:

- `crop-key`, `one-card`, `drag-group`: the Crop key lit by any correction and Reset
  clearing them, one step's card open at a time, drag to group.
- `exact-turn`, `upright-one-way`: straighten and perspective the same on every
  machine; Draw lines no longer skews a strongly leaning building.
- `crop-screen`: `rx-ui`'s shared crop screen, with sliders, arrow keys on the slider
  under the mouse, and the smush line without a hold; `rx-ui` 0.8.1. `Ruler.svelte`
  is kept, unused, for the Raw screen.
- `quiet-delete`: a deleted step slips away as the list closes its gap; `rx-ui`
  0.8.2.

Parts 1 and 2 (`docs/briefs/masks-and-pieces.md`) are finished.

Black and white, now in 0.19.0, is on the branch `bw-options` (worktree
`~/coding/photoraxia-bw`): a brief and two rounds of an options page. Round two
(`docs/options/black-and-white-2/`) waits for Phil's picks.

Also merged to `main`:

- `mask-parts`: the rest of the mask tools (SPEC 15.2): grow or shrink, color
  range, a mask from a Collage piece, Ellipse, Loop, flow and pen pressure, and
  Masks, the list. Pen pressure is tried with a simulated pen only.
- `slider-row`: every setting on one line, explanations behind an (i), and the
  Add mask key.
- `thumb-race`: a thumbnail two devices ask for at once no longer fails.
- `list-bar`: keys at rest are dim green; each card's sliders take the width its
  names and values leave; what is smushed is said in the Steps card; the Raw key
  shows a lock while smushed, and offers Unsmush. `rx-ui` 0.6.1 (tagged, pushed,
  pinned here).

Next, in this order:

1. **Phil tries them** on 7979.
2. The release, when Phil says, together with glitchRx 0.12.0.

It waits on:

- **Phil:** whether green and blue read on photos.
- **glitchRx's `v0.12.0`,** before the release: `main` pins its development
  tag, `core-v0.12.0-alpha.2`.

## Next up

- **0.18.0**, one big release (ROADMAP): the engineering, then masks and
  duplicating a piece.
- **0.19.0:** importing a card, and black and white, first; then several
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
