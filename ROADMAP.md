# Roadmap

Where photoRx is going, in order. Reorganized with Phil on 2026-12-01: first
an app usable for real culling, then formats and viewing, then the rest.
`SPEC.md` holds the behavior and the decision log (D-numbers); this file holds
the order. Each feature still goes through `~/.claude/feature-design.md`
(brief, options round, slices) when its turn comes.

Legend: ✓ done, ▶ in progress, ○ planned, ⏸ postponed (kept, no date).

## Done

- ✓ **Phase 0, prototype** (2026-11-30): scan, folder tree, grid, loupe,
  keyboard culling, token auth, LAN, CR2 previews, move relinking.
- ✓ **Phase 1** (2026-11-30): EXIF pass and info panel, capture-date order,
  ICC in thumbnails, watcher with live reload, virtualized grid, PWA, family
  top bar, light/dark toggle. Merged into `main` 2026-12-01.
- ✓ **Phase 2** (2026-12-01): backups, settings, culling in the grid, filter,
  export, soft keys, phone gestures, undo. Released as **0.1.0**.
  - ✓ The real app icon: an aperture (0.14.0, D-79).
- ✓ **Big libraries** (2026-12-01): scans that never block, rescans of
  changed folders only, the tree a level at a time, excluded folders,
  View all pictures in this folder. Released as **0.2.0**, running on
  prod.
- ✓ **Libraries** (2026-12-01): choose, switch and delete them in Settings;
  the 44 px family top bar. Released as **0.3.0**. Phase 2 is done, but for
  the app icon.
- ✓ **Quick culling wins** (2026-12-01): Rejects and star filters, sort
  order, grid size, the position line, file labels, `.glrx`, AVIF and
  Photoshop files. Released as **0.4.0**.
- ✓ **The culling toolkit** (2026-12-03): zoom, stacks, compare, bursts.
  Released as **0.5.0**.

## Phase 2: usable for real

| # | Item | Notes |
|---|---|---|
| 2.1 | ✓ **Deployment** to the glitchRx LXC, as glitchRx's: Phil's personal prod | Running since 0.2.0 (2026-12-01): `--root`, `docs/hosting.md` section 2. |
| 2.12 | ✓ **Choose the library in the app**, as glitchRx does | D-41, D-42: a database per library, settings in `config.toml`, switch by restart in place, delete a library. Released in 0.3.0. |
| 2.2 | ✓ **Database backups**: automatic, daily, on by default, a setting; `photorx backup` | D-24 |
| 2.3 | ✓ **Settings menu**: auto-advance, backups, and every later option | D-23; options round for where it opens |
| 2.4 | ✓ **Culling in the grid**: arrow keys move a highlight, culling keys apply, Space/Enter opens | Option A (Phil, 2026-12-01): a click still opens the photo |
| 2.5 | ✓ **Badge review** and the purple label key | Options round; include the grid's highlight ring (faint in the light theme) |
| 2.6 | ✓ **Basic filter**: picks only, a color | D-29 |
| 2.7 | ✓ **Export**: copy the files in view to the export folder | D-25, D-30 |
| 2.8 | ✓ **Keys and feedback**: soft keys, a card in dark mode, a lighter gray, the stamp and slide | D-31; the picker is in `~/.claude/patterns/keys/` |
| 2.9 | ✓ **Phone gestures** in the loupe: side taps, double tap to pick, flick down to reject | D-33, option A without an undo gesture |
| 2.10 | ✓ **Undo**: a key on the cull bar and Ctrl+Z | D-32 |
| 2.11 | ✓ **Double tap setting**; X and Info as soft keys | D-34 |
| 2.13 | ✓ **Big libraries** (0.2.0): usable at any size, and folders left out by choice | D-37, D-38, D-39. Released 2026-12-01 and running on prod. |
| 2.14 | ✓ **The family top bar at 44 px**, as glitchRx | Released in 0.3.0. |

## From 0.4.0: by release

Planned with Phil, 2026-12-01: after 0.3.0 the work is grouped by size into
releases rather than by phase, so small wins ship soon and the bigger
designs get a round of their own. Each release ends with Phil trying it
before it merges. The old phase numbers survive in the D-numbers' notes.

### 0.4.0: quick culling wins ✓ released 2026-12-01

Small items, each on its own branch; grid size and the position line
each get a short options round first, being new things on screen.

- ● **Rejects in the filter**, beside All, Picks and Unflagged, to review
  what was rejected (Phil, 2026-12-01). The flag keys became icons to
  save room (Phil, 2026-12-01): All, flag, slashed flag, slashed circle;
  on a phone Clear moves to the view toolbar, so the filter is one row.
- ● **Sort order**: oldest or newest first (Phil, 2026-12-01; by name
  was tried and dropped: date only, one key that flips, no drop-down).
  In a second toolbar under the filter row (Phil moved it out of
  Settings, 2026-12-01: too far away); still a setting that follows you.
- ● **Grid size**: larger or smaller thumbnails; pinch on a phone, a
  slider at the right end of the filter row on a desktop (option B).
  Remembered per device.
- ● **Position line**: a thin line across the top showing where the current
  photo sits between the first and last of those shown. Phil: subtle, a
  simple line; position only, not picks or progress through decisions. In
  the loupe the open photo; in the grid the scroll position (the
  highlight keeps itself in view, so the two agree). A short marker
  sliding along a faint track (option C); in the loupe, under the header
  with X and the name.
- ● **`.glrx` files** in the library: grid and loupe show the project's
  edited preview, labeled GLRX in the details (D-26).
- ● **Star filter**: at least N stars, five keys in the view toolbar
  (Phil, 2026-12-01: pulled forward from 0.6.0's filter bar).
- ● **File labels**: a translucent tag in the thumbnail's top right, over
  the photo and clear of the marks; one switch per format in Settings,
  GLRX alone on by default (Phil, 2026-12-01). PSD and AVIF read too
  (D-44).

### 0.5.0: the culling toolkit ✓ released 2026-12-03

One design round up front: stacks, bursts and compare share a
side-by-side view. Options chosen by Phil, 2026-12-02 (D-46); built in
four slices and merged 2026-12-03; not yet released.

- ✓ **Stacks**: one cell per shot (a RAF and its JPEG), a setting,
  expandable; the format badge in the loupe opens the stack's files side
  by side (D-22).
- ✓ **Burst grouping**: shots taken moments apart grouped into one cell,
  like a stack, opened to cull them (Phil, 2026-12-01: "sounds awesome").
  The gap that makes a burst needs an options round.
- ✓ **Compare**: two to four photos side by side, culled in place; the way
  to choose within a burst. Un-parked by Phil, 2026-12-01.
- ✓ **Zoom on demand**: Z and pinch (double tap is pick, D-33). The
  full-size JPEG inside the file, read only when zooming (RAF 4416 px, CR2
  full size).

**To revisit** (Phil, 2026-12-04; after 0.6.0 starts, not blocking it):

- ○ **Compare over a whole burst**: compare walks a burst two frames at a
  time, but nothing shows the run as a whole. A strip of the burst's
  thumbnails under the two panes, the kept frame and the current pair
  marked, tap one to bring it in. Likely the same strip edit mode uses
  to move between photos.

### 0.6.0: edit mode (D-40, D-45, D-47; SPEC 15) ✓ released 2026-12-04

The green tab becomes Edit (D-49); the editor is glitchRx's, copied
(D-50). Built in its own modules, in slices, the fun tools first.

- ● **The engine and the Edit tab**: edits kept in the data folder,
  steps with opacity, and glitchRx's tools used as they are (pinned to a
  glitchRx tag, its code never changed for this): levels, curves, HSL,
  color balance, and invert in its seven color modes, in glitchRx's own
  editor (D-50). On the `edit-mode` branch.
- ● **Selecting in the grid** (D-51): with a mouse, a click selects and
  Ctrl or Shift click adds; flag, star and color keys decide every
  selected photo. Edit stays off with nothing selected.
- ● **Select mode on a phone** (D-51, `docs/briefs/select-mode.md`): a
  tap opens, a long press starts selecting; a bar along the bottom with
  View, Edit, Export and the cull bar acting on the selection.
- ● **The edit filmstrip**: Edit with several selected opens them as a
  strip, edited **one by one**. Not a batch edit (Phil, 2026-12-04).
- ● **Export the edited photo**: glitchRx's export, copied (D-53): a
  download, Save into the export folder, the phone's share sheet and the
  save viewer, progress and Cancel, setlists out and in. Never written
  over.
- ● **photoRx's own tools** (D-55): exposure, white balance, sharpen and
  noise, in `rx-develop`, a crate shared with glitchRx; the tool groups
  Light, Color and Pixel (D-52).
- ● **Straighten** and **Perspective** (D-56, D-59): one turns the photo
  and one tilts it, each keeping its size; set on the crop screen and
  kept with the crop as the edit's frame, not as steps.
- ● **Crop** (D-56): glitchRx's crop screen, copied, framing the result.
- ● **Zoom** (D-56): glitchRx's, with full-resolution patches.
- ● **Crop screen modes** (D-58): Crop, Straighten and Perspective, with
  ruler dials; one undo step, Cancel puts everything back.
- ○ **Corners** (deferred, Phil, 2026-12-04): four-point perspective, a
  mode on the crop screen that would set the frame's same three values.
- ● **`.phrx` files, saving** (D-57): Picture or Project in the Export
  sheet; the same zip as a `.glrx`, carrying RAF originals too, location
  removed.
- ● **`.phrx` files, opening** (D-57): in the library, with a PHRX label;
  edit mode starts from the project's steps on the original inside, and
  Save over writes back into a project photoRx wrote.
- ○ glitchRx: open projects from its library the same way (Phil, later).

**To bring to glitchRx** (Phil, 2026-12-04: the crop tool should move
there; photoRx says when to switch):

- The crop screen's whole-pixel ratio fit, and its full-screen phone layout
  (glitchRx's own code; any time).
- `CropTool`'s optional hooks (D-58), unused by glitchRx until the next item.
- The geometry modes and ruler dials (`GeometryTool`, `Ruler`), once
  glitchRx runs rx-develop's warp, from a photoRx tag, whenever Phil
  wants them there.
- The `[frame]` table (D-59): glitchRx's setlist reader learns it with
  the warp, so a setlist from photoRx keeps its turn and tilts there.

**To revisit after 0.6.0** (Phil, 2026-12-04: "a little awkward", not
blocking the release):

- ○ **Opening on a slow network**: the loupe now waits up to 1.2 s for
  its sharp picture, the photo sinking meanwhile; still a little awkward.
- ○ **Changing folders on a slow network**: after 0.4 s the old folder
  clears to "Loading...", then thumbnails fill in. Likely fix: keep the
  old view with a small loading sign until the first screenful is ready.

### 0.7.0: RAW and DNG (D-47; SPEC 15.9) ✓ released 2026-12-04

Right after the first edit release (Phil, 2026-12-03: "pretty quickly").
Brief and research first: `docs/briefs/raw-and-dng.md` (2026-12-04,
six questions for Phil).

- ● **Raw decoding** of RAF, CR2 and DNG, as a crate shared with glitchRx
  (which takes it up in its own release): `crates/rx-raw`, built
  2026-12-04 (decoding, developing, golden hashes, the Neutral look).
- ● **Edit raw files**, not their embedded JPEGs: built 2026-12-04 (D-61):
  raws develop in edit mode at 16 bits, 16-bit TIFF and PNG exports, the
  DNG kind, CR2 and DNG in projects. The Raw card and screen (D-62):
  white balance, exposure, highlights, the gray-point picker.
- ● **Export DNG**: built 2026-12-04 (D-63): a RAF or CR2 left as it is
  as a raw DNG, an edit as a 16-bit linear DNG. Checked in darktable:
  with its default curve off, a linear DNG renders within a quarter of a
  level of photoRx's own picture. Not checked in Lightroom (Phil has none
  at hand; D-12).
- ○ **More raw settings** (Phil, 2026-12-04: after the DNG export), only
  the ones that belong before the steps:
  - → **Noise reduction** (moved to 0.10.0), on the sensor data before the tone curve;
    matters most at high ISO.
  - ⏸ **Lens corrections**: vignetting, distortion and color fringing,
    from lens profiles or a DNG's own corrections (phone DNGs' dark
    corners). Waits on beta feedback (below).
  - → **Highlight reconstruction** (moved to 0.10.0): clip blown areas to white, or rebuild
    their color from the channels that did not clip.

### 0.8.0: masks (D-64) ✓ released 2026-12-05

Phil, 2026-12-05: "the biggest thing I want in photoRx", soon. Brief:
`docs/briefs/masks.md`.

- ✓ **Masks render:** photoRx's tools take glitchRx's masks; the overlay.
- ✓ **Painting: brush, pen, brightness range**, the step card's mask list,
  the venetian mask and the apple, phone and desktop.
- ✓ **Gradient, radial, rectangle;** copy and paste between steps
  (came with the painting, being glitchRx's same code).
- ○ **The note to glitchRx,** after the release, once Phil has used masks
  (the intersect jump in the list is a candidate, Phil 2026-12-05: "leave it
  for now").

### 0.9.0: keywords and metadata ✓ released 2026-12-05

Phil, 2026-12-05: "Keywords especially. Metadata editing for here
especially." Brief: `docs/briefs/keywords.md` (D-66). Built 2026-12-05.

- ○ **Revisit: keywords on stacks.** The selection sheet changes the shown
  file of each stack (a RAW+JPEG pair, D-22) or burst, not every file, as
  flags do; Phil, 2026-12-05: "fine for now, but that might be a
  revisit".

- ✓ **Keywords** (nested: `places/philly`), title, caption and notes, on a
  photo in the loupe and on a selection in select mode (SPEC 8).
- ✓ **Keywords already in the files** read in (most of the library
  carries IPTC keywords from another program).
- ✓ **A keyword in the filter** (the view row's Keyword key), and a
  library-wide keyword list (rename, merge, delete).
- ✓ **Exports carry them:** keywords, title and caption in an XMP packet
  inside exported edits (JPEG, PNG, TIFF, DNG).

### 0.10.0: tone and color (D-67) ✓ released 2026-12-05

Phil, 2026-12-05. Brief: `docs/briefs/tone-and-color.md` (decided, D-67). In the shared crates (D-48), for glitchRx to take
up or not.

- ● **Raw toolbox: White point and Black point** (slice 1; named Blacks
  and Whites until the release).
- ● **Raw sensor: a tone curve** (slice 5): the Curve key in the Raw bar.
- ● **Rebuilt highlights**, and the raw's clipped areas shown (Phil,
  2026-12-05; `docs/briefs/tone-eq-noise-highlights.md`), first behind a
  Detail key, later in the one Raw toolbox; the bar's dials became plain
  sliders.
- ● **Raw noise reduction**: luminance and color (same brief).
- ● **Zone EQ** as a step: brightness by zone, edge-aware (Phil,
  2026-12-05, layout C; darktable's tone equalizer), with the map key
  and the pipette.
- ● **Detail EQ** (Phil's "clarity"), a curve across the size of detail
  (2026-12-05, option B), replacing slice 2's Local contrast slider;
  edge-avoiding wavelets, no halos. The three curve tools under an EQ
  group.
- ● **Vibrance and Saturation** (Phil, 2026-12-05, option C): in the Raw
  bar and as a step, one engine.
- ● **Dehaze** (same day, option C): in the Raw bar and as a step.
- ● **Raw Sharpen** beside noise reduction; the Raw toolbox in one grid,
  no Cancel (same day).
- ● **Zoomed view speed** (same day, `docs/briefs/zoomed-speed.md`): the
  part on screen rendered alone, live while a slider moves.
- ● **Hue EQ** (named Hue curves until the release), the engine and the card: hue, saturation and
  brightness curves across the hue circle in OKLCh, in tabs (slice 3).
- ● **Hue EQ: picked on the photo**, and the photo's own colors
  behind the curve (slice 4).
- ● **Neutrals EQ**, tinting grays by brightness, with a color guide up
  its side: a tab of Hue EQ at first, a step of its own at the release
  (Phil, 2026-12-05: it works and feels unlike the hue tabs).
- ● **Raw Highlights and Shadows signed**, plus brighter (developing
  version 2, old edits upgraded as they are read).
- ● Fixed on the way: the sharp zoomed picture stayed hidden after a
  change that ended where it began (glitchRx has the same bug).

### 0.11.0: finding things

Brief and calls by Claude at Phil's request (2026-12-06:
"Write your own brief for 0.11.0. Work end to end on it"):
`docs/briefs/finding-things.md`, D-68. Built 2026-12-06, waiting for Phil
to try it.

- ● **Batch culling**: select several photos (Shift/Ctrl-click, built in
  0.6.0) and now by dragging across them (a long press and slide on a
  phone), Select all (Ctrl+A) and Shift+arrows; a decision applies to all.
- ● **Filter bar and search**: flags, colors, stars and keywords (built),
  and the Find sheet: words over file and folder names, titles, captions,
  notes, keywords, cameras and lenses, plus file type, camera, lens and
  date lists with counts.
- ● **All photos**: one grid of the whole library, at the head of the
  folder list (D-39 built the view in 0.2.0).

### 0.12.0: the site

Phil, 2026-12-05: the site moves up, and "I don't want to worry about
pulling either of these sites or app from prod or deploying the site
anymore after successful tests and push to main. I want it to
automatically deploy after I tag and push." For photoRx and glitchRx
alike. Phil, 2026-12-06: CI/CD waits for 0.14.0; 0.12.0 and 0.13.0 are
built back to back, briefs and calls by Claude ("Just go off king. I
trust you."): `docs/briefs/site.md`.

- ● **A photoRx site** mirroring glitchRx's (built 2026-12-06, D-69;
  waiting for Phil's notes; where it is hosted is his call) (`site/`: Astro, docs and a
  showcase gallery, plain static files, nothing loaded from elsewhere)
  (Phil, 2026-12-05: "soon"; moved here from "Alongside").
### 0.13.0: corrections (D-70)

The photo-nerd corrections moved up from "Pending beta feedback". The
exports first planned here moved to 0.14.0 (Phil, 2026-12-06: "pause on
the exports work").

- ● **Retouch**: spot healing and cloning, for dust and blemishes: a spot
  copied from a source photoRx picks nearby, blended in (Heal) or as is
  (Clone).
- ● **Vignette and Grain.**
- ● **Lens**, by hand and from the camera: distortion, vignetting and
  color fringes; the camera's own correction read from a Fujifilm RAF or
  a DNG. lensfun and CR2 stay out.
- ● **Perspective by drawn lines** (guided upright): Draw lines on the
  crop screen's Perspective mode, and the dials are set to make them
  straight.

### 0.14.0: exports, open folders, the desktop app, and releases that deploy themselves

Brief and slices: `docs/briefs/release-0.14.0.md` (Phil, 2026-12-06:
"Stop after each slice").

Exports moved here from 0.13.0 (Phil, 2026-12-06), as the 0.13.0 brief
planned them (`docs/briefs/export-and-corrections.md`, decisions 5 and 6):

- ● **XMP sidecars** into the data folder (SPEC 9), with the `rsync`
  line to put them beside the photos (D-71).
- ● **CSV and JSON lists** of the photos in view, versioned (D-71).
- ● **Contact sheet** (Phil, 2026-12-05): the selected or filtered photos
  as a PDF, a grid of [columns] x [rows] per page, the margin in mm or
  inches, Letter or A4, file names under each cell, and a heading (the
  folder and date, your own, or none); the cell size follows and is
  shown. Pure Rust (no system tools), the grid thumbnails embedded as
  JPEG (D-73).

Phil, 2026-12-06, with production moving to the desktop:

- ● (photoRx, D-76; glitchRx at the next handoff) **Folders the browser may open, for both apps**: today the folder
  browser (library and export folder) stops at the home folder; a
  configurable list of allowed folders (say `/gamehenge/photography`)
  instead, built the same way in photoRx and glitchRx. Until then, a
  read-only bind mount into the home folder works.
- → 0.15.0 **Production on the desktop**: revisit where prod runs (the LXC has
  6 cores, the desktop 16; rendering scales with cores). The likely
  plan: the USB mirror `/gamehenge/photography`, read-only, as the
  library (local ZFS; NFS is slower and gets no change events), the
  data folder on local SSD, prod's data folder copied over. Decided
  then, with CI/CD below.
- ● (D-81) **Vignette and Grain render only the part on screen** when zoomed:
  they need only each pixel's place, not the whole picture (today they,
  Lens and Retouch make a zoomed view render the whole photo).

CI/CD moved here from 0.12.0 (Phil, 2026-12-06: "Hold off on CI/CD till 0.14.0").

- → 0.15.0 (rescoped: prod is photoRx from the AUR on the desktop) **CI/CD for both apps**: pushing a tag (`vX.Y.Z`) runs the gate, and
  when it passes, prod and the site update themselves; no more pulling,
  building and restarting by hand, nor `just site-deploy`. Covers, for
  each app: personal prod (photoRx and glitchRx in their LXC, today
  `git pull --ff-only && just build-all && systemctl restart`), the site,
  and **glitchRx's beta server** (its `docs/hosting.md` section 10, today
  updated by checking out the tag). A brief first: it is the first CI
  for either, the servers sit on the LAN behind no open ports, and a
  deploy must never reach the read-only library or a tester's data. The
  options to weigh: GitHub Actions with a self-hosted runner on the LAN
  (`gh` is installed and signed in here), a small timer on each server
  that watches for new tags and deploys itself (nothing on GitHub holds
  a key to the house), or Actions building release binaries that the
  servers fetch (this folds in "Release builds", moved here from Later).
  Each deploy keeps the previous build to roll back to, and a failed
  build leaves the old one running.

Also in 0.14.0, from Phil's options round of 2026-12-06 (brief, slices
7 to 12): Save as names and the Downloads folder, contact sheet fonts
(D-75), the Raw toolbox as cards in the step pane (D-77), the Lighting
step (D-78), the aperture icon (D-79), the waiting signals and the
desktop opening (D-80); and raws in edit mode developed on the first
touch of a tool.

Packages, Phil, 2026-12-05: "tauri and aur to start maybe? Prob the easiest."
Phil, 2026-12-06: the Linux desktop app first, installed on this desktop;
the AUR package and macOS move to 0.15.0 ("I need to be at a desktop for
that").

- ● **A desktop app (Tauri)**, Linux, installed with `just install-desktop` (D-72), following glitchRx's (`glitchrx-desktop`,
  its D-35): the server started in-process on `127.0.0.1:0` with a
  random per-launch token and a native window on it, native dialogs
  served from the server side, a user-local install script for Linux,
  deb and AppImage bundling. Reuse what can be reused, not re-invent.
### 0.15.0: packages

Moved out of 0.14.0 (Phil, 2026-12-06), after the Linux desktop app.

- ● (0.15.0) **An Arch (AUR) package**, from scratch (glitchRx has none yet): the
  binary, its systemd unit and the desktop app; one for glitchRx too
  once it is proven. Built, with CI and the release workflow; the first
  AUR push waits on an AUR account (registration closed, 2026-12-07).
- ● (D-83) **Keep running and Open to other devices** in the desktop
  app's Settings (brief slice 5, option 4A): the systemd user service, the
  address with a QR code, the token kept between starts with Copy and
  New, and the sign-in cookie named per port. glitchRx's half is in its
  brief.
- ○ **macOS: the desktop app built and tested on a real Mac** (Phil,
  2026-12-06: "like glitchrx has"), following glitchRx's `docs/macos.md`
  and its roadmap's "macOS build for friends": a `docs/macos.md` of
  photoRx's own (one-time setup, build check, icon, building the app,
  Gatekeeper and signing, a static libjpeg-turbo so a sent build runs
  without Homebrew), walked top to bottom on a Mac. The app draws with
  WebKit there, not Chromium, so the grid's pinch and sweep, the editor's
  stage gestures (masks, Retouch's spots, Draw lines) and the crop
  screen get a pass in Safari's engine. Sending a build to a friend
  without the Apple Developer Program: the first-open warning, Open
  Anyway or `xattr -dr com.apple.quarantine`. Signing and notarization
  only for a wider release.
  Kept in sight (Phil, 2026-12-07: "not park worthy"). First Mac
  `just check`, 2026-12-07: `notify` failed to compile (its FSEvents
  watcher's crates were off with its default features); fixed on
  `macos-notify`. Next on a Mac: `just check` again, then the
  desktop crate's `PR_SET_PDEATHSIG` guard (`docs/macos.md`, section 2).

### Alongside, any time: in step with glitchRx

Phil, 2026-12-05: the two apps grow parallel rather than opening each
other's files (D-65).

- ○ **The shared crates and UI package** (D-9): the server shell, token
  auth, design tokens and the UI kit first; then the editor and masks,
  copied today from glitchRx (D-50, D-64), so a fix lands in both.
- ○ **UI improvements made in one app go to the other**, noted in both
  CHANGELOGs as now.

## Postponed

- ⏸ **Smart collections**: saved filters. Phil's name for the button: "Save
  this view", at the right end of the filter row. Parked by Phil,
  2026-12-01: exports cover it for now; core culling first.

- ⏸ **A histogram** in the photo view: not for culling (Phil, 2026-12-01);
  perhaps in edit mode.
- ⏸ **Print** (Phil, 2026-12-05: postponed from 0.12.0):
  - **Print sizes** (Phil, 2026-12-05: 4x6, 5x7 and 8x10 are all he
    prints): an export at the paper's size and resolution, the crop held
    to the print's ratio (4:5 is a crop ratio already; 5:7 joins it; 4x6
    is most cameras' own 3:2), a border if wanted, and optionally
    converted to a paper profile (ICC) for the printer and paper used.
    Printed from the phone or a desktop as any file is.
  - **Printing straight to a network printer,** if the print-size export
    leaves a real gap. Needs a decision of its own: it is photoRx's first
    network call (SPEC 2 forbids runtime network calls today), and
    whether a paper profile can be honored depends on the printer. A
    brief of its own when its turn comes.
- ⏸ **Local Highlights and Shadows** (local tone mapping: regions moved
  by an edge-aware brightness map, so the sliders can go further than one
  curve allows). On hold, Phil, 2026-12-05: "I like how it is currently."

## Pending beta feedback

Phil, 2026-12-05: the photo-nerd gaps, held until testers say which
matter.

- ○ **A histogram with clipping warnings** in edit mode (the raw's
  clipped areas come with rebuilt highlights, 0.10.0).
- ○ **Copy edits to many photos** (see "Copy and paste steps" below).
- ○ **Wider color**: export in Display P3 or a wider space, profile
  embedded.
- ○ **Soft proofing** with a paper's profile (with the print work, postponed).
- ○ **A black and white group** (Phil, 2026-12-08, brainstorm, no brief or
  spec yet; a Topaz B&W Effects-style category, three tools, kept modest).
  Its own tool group beside Light, Color and Pixel (D-52); name, presets and
  layout go through an options round first. Build Conversion first.
  1. **Conversion**: the black and white mixer (how bright each color
     becomes in gray) with photographic presets: lens filters (red, orange,
     yellow, green, blue), film responses (panchromatic, orthochromatic,
     infrared-like; could follow the published spectral sensitivity curves
     of Ilford and Kodak stocks) and a manual per-hue mode.
  2. **Tone by zone**: the Zone System (zones 0 to X) and paper grade
     (0 to 5), as curves in a darkroom's words.
  3. **Toning**: split toning for shadows and highlights, with darkroom
     presets (selenium, sepia, platinum, cyanotype) and a paper base tint.
  Film grain (0.13.0) already exists and would sit with the group.
- ○ **LUTs** (`.cube` files) as a step.
- → **Vignette and grain, spot healing and lens corrections**: moved up
  to 0.13.0 (Phil, 2026-12-05).
- ● ~~A detail equalizer~~: built in 0.10.0 as Detail EQ.

## Later, in no set order

- ○ **Several photos in one window, in both apps** (Phil, 2026-12-09; a
  big feature, kept in parity with glitchRx). Starts with a single-instance
  plugin, so a second double-clicked file reaches the running app (D-86's
  gap on Linux), and a tab for a second image in the one window. A
  glitchRx effect already brainstormed needs a second image. Then, built
  on it: copy a mask from one photo to another, copy a step (a jam) from
  one to another, and a cut tool that moves the pixels inside a mask.
  Note only; a brief of its own when it comes.
- ○ **Import a shoot or a card** (Phil, 2026-12-08): bring a memory card's
  photos, or a shoot's folder, into the library from within photoRx. The
  library's files are never changed (SPEC section 2) and there is no import
  step by design (the index follows the disk), so this is copying new files
  onto the disk, into a place the user chooses, never over anything. Open
  questions for its brief: where the copies go and how they are named and
  foldered (by date, by shoot), skipping what is already in the library
  (fingerprints, D-11), verifying the copy, and whether to offer ejecting
  the card. Needs its own brief and an exception written into the
  invariants first.
- ○ **A film scanning app, a sister to photoRx and glitchRx** (Phil,
  2026-12-08; just a note, not for this repository). Epson Scan 2's Linux
  frontend is poor to use; Phil's scanner is an Epson V600. The layer
  below is open: SANE (`sane-backends`, `scanimage`, the `epson2` and
  `epsonds` backends), plus Epson's published Epson Scan 2 source. Ideas:
  a strip preview with frame detection, per-frame crops, multi-sampling,
  raw 16-bit linear output, infrared dust removal if the V600's backend
  exposes it (to check). Its files would land in a folder photoRx indexes.
  Check first what the V600 supports under SANE. Negative inversion was
  discussed and set aside (Phil: not convinced), density-based math and
  roll settings included.
- ○ **Check: PWA blur on iPhone** (Phil, 2026-12-08). The blur at the top
  of the screen appears in an unrelated RSS PWA he made too, so it is
  iOS's standalone-PWA behavior and not photoRx's. A workaround to try:
  a solid gray background for the first few pixels under the status bar.
  Note only; nothing built.
- ● (0.15.0, D-82) **The editor's panel width, by hand, from glitchRx** (Phil,
  2026-12-07: "make that sidebar bigger and smaller as needed"; glitchRx
  D-103). On a desktop, the panel's left edge is a resizer (an ARIA
  separator): drag, arrow keys (Shift for bigger steps, Home to reset),
  double-click to reset; 320 to 760 px, always leaving the photo 360 px;
  kept per device in localStorage. With it, glitchRx gives the rail's
  column to the photo in Edit mode (`.rail-away` at `1fr var(--panel-w)
  0px`) rather than to the panel, as photoRx's 0.14.0 does: Phil, "why
  didn't I think of the picture getting bigger". To read: glitchRx's
  `web/src/App.svelte` (the `.resizer` and `--panel-w`) and
  `web/src/lib/panelwidth.ts`.
- ● (checked 2026-12-07: no overlap; photoRx's editor is its own layer under the top bar, z-index 1 below the bar's 2) **Check: the rail over the Export tab** (glitchRx fix cff42df,
  2026-12-07). glitchRx's effect rail is `z-index: 5` (its menu flies over
  the panel), above the top bar's 2, so it hid the 4 px the Export tab
  hangs below the bar; glitchRx lifted `.bar.top` to 6. photoRx's editor
  rail (`editor/components/EffectRail.svelte`) is also 5: look for the
  same overlap at the editor's top right.
- ● (0.15.0, D-82) **Young Serif on the green tab** (Phil, 2026-12-07, glitchRx D-104:
  "Anything in that green accent tab to young serif"). glitchRx sets
  `--font-head` at weight 400 on the Export (or Done) tab's word
  (`.end .label` in `TopBar.svelte`). photoRx should do the same in its
  top bar. glitchRx's rail menu now names its effects in Young Serif, as
  photoRx's already does; the group names stay in Outfit in both.
- ○ **A beta server** for friends and testers, in its own container with nothing personal, for photoRx and glitchRx alike (Phil, 2026-12-01). Needs separate sessions or a view-only mode first.
- ○ **Packages for the suite** (Phil, 2026-12-01: when someone wants to install it), after release builds: Debian and Fedora packages (the AUR package and the Tauri app come first, in 0.14.0), and a container image for NAS users, each with its systemd unit or compose file; one for photoRx and glitchRx together. Linking libjpeg-turbo statically, as glitchRx plans for its macOS build, leaves a single file with nothing to install beside it. What already keeps this easy, and should stay so: one binary with the web app inside, data in one folder (`~/.local/share/photorx`, `--data`), settings by flag or environment, no network calls, and data folders from any older version opening in a newer one.
- ○ **A haptic tick** on each decision: iOS 18's switch trick, Android's vibration; a setting (Phil, 2026-12-01: later).
- ○ **Redo**, if undo turns out to need it.
- ○ **Copy and paste steps** from one photo to others (Lightroom's Copy
  Settings): an idea for later, not batch editing (Phil, 2026-12-04).
- ○ **Hardware keys as a theme** (style C in `~/.claude/patterns/keys.md`), a toggle in Settings; Phil will tweak the look first (2026-12-01).
- ○ A view-only mode for guests, before sharing the Cloudflare link widely
  (everyone with the token can change decisions today).
- ○ More RAW formats (Nikon, Sony, DNG), full RAW decoding.
- ○ **Painting masks through the turn and tilts** (D-64): only if using
  masks on straightened photos asks for it.
- ○ **Correcting the capture date and adding a location** (film scans, a
  camera with a wrong clock): overrides what the camera wrote, so it
  changes sorting and stacks; a brief of its own.
- ○ Duplicates, multi-user, a command-line tool,
  reading existing XMP sidecars into the index.
