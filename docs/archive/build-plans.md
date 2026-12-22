# photoRx: build plans (archive)

The plans each phase and release was built from, moved here on 2026-12-09: phases 0 and 1 and the edit-mode draft from `SPEC.md` (sections 11 and 15), and phase 2 to release 0.15.0 from `ROADMAP.md`. History only: what shipped is in `CHANGELOG.md`, how it behaves now is in `SPEC.md`, and what is still to do is in `ROADMAP.md`.

## From SPEC.md

### Section 11: phases 0 and 1

The order of the work from phase 2 on is in `ROADMAP.md` (reorganized
2026-12-01); this table is kept as the record of phases 0 and 1.

| Phase | Scope | Status |
|---|---|---|
| 0, prototype | Serve `~/Pictures` read-only: scan, folder tree, grid, loupe, JPEG + RAF previews, token auth, LAN. Plus pick / reject, color labels and stars from the keyboard, stored in SQLite, so a real cull pass can be tried. No watching yet (scan at startup + a rescan button). Plain styling. | Done 2026-11-30: browse, grid with cell dividers, loupe, auth, CR2, subfolders, culling keys with a provisional cull bar and grid badges, move relinking, read-only mount check. Awaiting Phil's review |
| 1 | MVP step 1 done properly: EXIF header pass and the EXIF panel, watcher, virtualized grid, PWA, styling per the confirmed preset | Built 2026-11-30: header pass (EXIF + fingerprints, schema v2), capture-date order, info panel, ICC in thumbnails, watcher with live GUI reload, virtualized grid, PWA. Top bar and theme toggle (D-21). Open: the real app icon |
| 2 | Culling done properly: phone gestures, auto-advance, compare, badges and their options round | |
| 3 | Filters and smart collections | |
| 4 | Keywords, title, caption, notes | |
| 5 | Export: selects, XMP, manifests | |
| 6 | Extract shared crates with glitchRx (D-9); the handoff was dropped (D-65) | |
| Later | Other RAW previews, full RAW decode, recipe edits, duplicates, multi-user, Tauri app, CLI batch commands, reading existing XMP sidecars into the index | |

#### Phase 0: deviations from this spec

- One crate, not three (allowed by 3.2).
- Fingerprints were made when a thumbnail was first shown, not by a header
  pass (fixed in phase 1: the header pass makes every fingerprint).
- Thumbnails did not carry the source's ICC profile (fixed in phase 1:
  thumbnails v2 embed it; Adobe RGB and Display P3 checked on real files).
- A folder's photos come in one response, without paging, and the grid is not
  virtualized (phase 1: the grid is virtualized. The single response stays: about
  80 bytes a photo, so 100 KB at 1,237 photos and under 1 MB at 10,000. Paging
  waits until "all photos" views make it matter).
- Thumbnails are cached by the browser for an hour, not forever under
  fingerprint URLs.
- Culling worked in the loupe only (phase 2: the keys work on the grid's highlight, option A).
- The top bar was a plain bar, not the family hanging-tab pattern (phase 1: built, D-21).
- Phase 1: installable as a PWA (manifest, icons, iOS meta tags), without a
  service worker, which browsers allow only over HTTPS or on localhost. The
  manifest and icons are served without the token, as in glitchRx. The icon is
  an aperture since 0.14.0 (D-79).
- Added beyond the plan: CR2 previews, the subfolder list, cell dividers.


### Section 15: the edit-mode draft

A draft, written 2026-12-03 at Phil's request; Phil's answers of the same
day are folded in (D-47). What is left is the options round for the
layout (15.6).

#### 15.8 Slices

The fun ones first (Phil, 2026-12-03: levels, curves, HSL and every
invert, to play with early):

1. The engine and the Edit tab: the `edits` table, setlist reading and
   rendering, the step list, with levels, curves, HSL, color balance and
   invert, and opacity.
2. Export of the edited photo.
3. photoRx's tools: exposure and white balance, then sharpening with
   noise reduction.
4. Geometry: crop, straighten, perspective.
5. `.phrx` save and open (D-57).

Then 0.7.0, RAW and DNG (15.9); then masks (0.8.0). The glitchRx
handoff was dropped (D-65).

#### 15.9 RAW and DNG (0.7.0, right after edit mode; D-47)

Decided in D-60 (brief `docs/briefs/raw-and-dng.md`) and built as D-61
to D-63; the shared crate is
`crates/rx-raw` (its README). The research notes below are as written
before the brief.

Today photoRx shows a RAW by the JPEG inside it, and an edit would apply
to that JPEG. Phil, 2026-12-03: real raw work as soon as the first edit
release is done; working with DNG, exporting it, and editing raw files
matter most. The library holds many RAF and CR2 files.

- **Raw decoding as its own shared crate,** depending on neither app,
  used by photoRx first and by glitchRx when it takes it up in its own
  release. That keeps D-45's rule while the feature lands in both. The
  order against glitchRx's 16-bit release is in D-48.
- **The decoder leans Rust** (Phil, 2026-12-04): `rawler` first, if it
  handles the X100V's X-Trans RAFs well; LibRaw only if it does not.
- **No conversion to DNG first:** every raw has to be decoded either way,
  and a decoder reads RAF, CR2 and DNG alike. DNG is then an export
  format (a RAF or CR2 written out as DNG, into the export folder, never
  over the original) as well as one to read.
- **Research for its brief:** the decoder (`rawler`, the pure-Rust library
  behind dnglab, which also writes DNG, or LibRaw through C), its license,
  and Fujifilm's X-Trans sensor; a raster wider than 8 bits before the
  steps, which glitchRx's tools would need to accept (a later glitchRx
  change), or a development step that hands them 8 bits.

#### 15.10 Out of scope for the first release

Masks (later, from glitchRx), layers, retouching and healing, presets,
batch edits (copy an edit to many photos: a strong candidate soon), raw
development (0.7.0), 16-bit output, lens corrections.

#### 15.11 Decided (D-47, Phil, 2026-12-03)

1. The mode switch: an Edit tab like the Export tab; the options round
   settles the layout.
2. Opacity in the first release; masks later, from glitchRx.
3. Names: Edit, Steps, and the tools' plain names (Phil may rename them).
4. `owner = "photorx"` on photoRx's steps; straighten and perspective
   stored with the crop.
5. RAW and DNG right after the first edit release, as a shared crate.
6. Slices: the fun tools first (15.8).

## From ROADMAP.md

### Done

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

### Phase 2: usable for real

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

### From 0.4.0: by release

Planned with Phil, 2026-12-01: after 0.3.0 the work is grouped by size into
releases rather than by phase, so small wins ship soon and the bigger
designs get a round of their own. Each release ends with Phil trying it
before it merges. The old phase numbers survive in the D-numbers' notes.

#### 0.4.0: quick culling wins ✓ released 2026-12-01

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

#### 0.5.0: the culling toolkit ✓ released 2026-12-03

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

#### 0.6.0: edit mode (D-40, D-45, D-47; SPEC 15) ✓ released 2026-12-04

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

#### 0.7.0: RAW and DNG (D-47; SPEC 15.9) ✓ released 2026-12-04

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

#### 0.8.0: masks (D-64) ✓ released 2026-12-05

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

#### 0.9.0: keywords and metadata ✓ released 2026-12-05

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

#### 0.10.0: tone and color (D-67) ✓ released 2026-12-05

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

#### 0.11.0: finding things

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

#### 0.12.0: the site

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
#### 0.13.0: corrections (D-70)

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

#### 0.14.0: exports, open folders, the desktop app, and releases that deploy themselves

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
#### 0.15.0: packages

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

#### 0.16.0: groups and smush, from glitchRx ✓ released 2026-12-13

Feature parity with glitchRx 0.10.0's edit mode (Phil, 2026-12-12). The
design is glitchRx's, from the shared options round
(`docs/options/2026-12-11-groups-and-smush.html`; glitchRx's SPEC 8.5,
8.6); the editor's parts are copied from glitchRx's `web/src`. The word is
smush, with "steps" where glitchRx says jams. glitchRx's other 0.10.0
additions (Compressor, Limiter, Vocoder, pictures, sounds, pixel layout,
BMP, Shake) stay glitchRx's.

Different in photoRx:

- The crop, straighten and perspective run after the steps, so they stay
  live while smushed (glitchRx fixes its crop). The raw settings shape
  the picture the steps start from: like glitchRx's crop, they are fixed
  while smushed.
- photoRx runs its steps itself (`edit::render`, `edit::part`): a group
  that blends keeps the picture going into its first step and blends over
  it after its last; for a part, a blending group counts as reaching the
  whole picture, so it falls into the prefix. A cut before a step uses
  `Recipe::upto`, so a group cut in half does not blend.
- The smushed picture is disposable: held in memory a few at a time,
  and a saved edit keeps its steps, which make the same picture again
  when it is not held (exports are byte-identical either way). Only a
  one-way smush (a `.phrx` saved without its steps) needs its picture,
  read again from that project.
- Measured on the branch: heavy steps (sharpen with noise, Zone EQ,
  Detail EQ) smushed, a slider below moves in 13 ms instead of 400 (JPEG)
  and 28 ms instead of 450 (RAF). A 26 MP raw's smushed picture is a
  140 MB PNG in the `.phrx`.
- A `.phrx` with a smush carries the smushed picture (16-bit PNG for a
  raw or 16-bit photo) and is project version 3; others stay as before.

Slices, each its own commits:

1. ✓ Groups in the engine: render, parts, the mask view of a group's
   mask, the DTO's groups, `Recipe::upto`. Tests against glitchRx's own
   render of the same setlist.
2. ✓ Groups in the editor: Group and Ungroup in Edit mode, the green
   panel with its Toolbox (opacity, mask), the count of selected steps up
   top. Preset groups stay as they are.
3. ✓ Smush on the server: the smush endpoint (full size, as an export),
   the smushed picture held, `.phrx` version 3 written and read, Keep the
   smushed steps.
4. ✓ Smush in the editor: Edit mode's Smush menu, the smushed card, the
   smush line, Keep the smushed steps in the save dialog's Project tab,
   the Raw card fixed while smushed.
5. ✓ SPEC, end-to-end tests (smush through a masked group, what a
   project keeps), phone and desktop screenshots. The CHANGELOG goes on
   the release branch.

#### 0.17.0: opening `.snrx`, tabs that keep their settings, quarter turns ✓ released 2026-12-19

Planned as one release with the engineering work; split on 2026-12-19,
the engineering going to 0.17.1 (`ROADMAP.md`).

**Order** (Phil, 2026-12-19): ● `.snrx`; ● quarter turns; then (1) ● the
PWA blur test page and the icon background, together; (2) ● the small items, matching glitchRx where it has them, with the
bottom bar made the same in both and the add tab on the desktop (Phil,
2026-12-19); (3) ● the tabs brief and options round here, then ● the
handoff to glitchRx (it builds the tabs, the shared core first, and
copies the rest under "To bring to glitchRx"), in one trip, then ●
photoRx's fields on its `v0.11.0`; (4) ○ the engineering work last: glitchRx
0.11.1 builds it first, and photoRx copies it after.

##### Opening `.snrx` (photoRx's own, from scanRx) ●

Brief: `docs/briefs/snrx-open.md`; behavior: SPEC 15.5. Built on
`snrx-open`, merged: a `.snrx` is a photo kind shown by its preview, with an SNRX
label, never stacked; Edit opens its 16-bit positive; the info panel
shows its scan and conversion; a project from one carries the positive.
The `phrx` fuzz target below takes this reader too.

##### Tabs that keep their own settings (glitchRx builds it first) ●

Brief: `docs/briefs/tabs-own-settings.md`. Options round decided
(Phil, 2026-12-19: 1A 2A 3A 4B, the recommendations):
`docs/options/2026-12-19-tabs.html`. Built in glitchRx 0.11.0; photoRx's
fields merged from `tabs`, on glitchrx-core `v0.11.0` (its `TabbedFields`,
`lib/tabs.ts` and the field props, as there).

Phil, 2026-12-19: in Color balance, Hue and saturation, Curves and Levels,
each tab should keep its own settings, with Hue EQ's dot on a changed
tab. Today each of these tools is one step whose tab says what it
targets (`tones`, `range`, `channel`), sharing one set of values, so
switching tabs moves the edit. Hue EQ (photoRx's own) keeps a value per
tab. Needs a brief and an options round.

- The four are glitchRx's effects, in `glitchrx-core`: glitchRx changes
  them (a setlist format version, with a migration that moves an old
  step's values into the tab it targeted), tags a release, and photoRx
  takes the pin and the editor's fields.
- The likely shape: Color balance holds shadows, midtones and highlights;
  Curves and Levels hold an RGB curve or level plus one for each of red,
  green and blue, applied in that order; Hue and saturation holds a master
  plus one per color range.
- Decided: one value per color, several selected edited together, a
  slider over different values showing "mixed"; All a rainbow dot, Hue
  EQ's dot under a changed color; Curves draws the other changed curves
  faintly. No color picker in Hue and saturation: that is Hue EQ's.

##### Quarter turns, in Crop and in culling (photoRx's own) ●

Phil, 2026-12-19: a turn-left and a turn-right button in Crop mode, just
the two arrows (Lucide `rotate-ccw`, `rotate-cw`), at the right of Crop |
Straighten | Perspective. Built on `quarter-turns` (SPEC 15.6): the
frame's `turns` apply as the photo is read, so the masks, spots, crop and
tilts move with the photo. A turn shows at once (the last picture drawn
turned while the new one comes). Also on that branch:

- **Turn while smushed** (Phil: "if we can make it so"), one-way smushes
  included: the frame records the turn the picture was made at
  (`smush_turns`), and the server turns the picture as it reads it.
- **Turn in culling** (option A, Phil, 2026-12-19): one Turn key
  (clockwise) before Undo on the loupe's cull bar and the select bar, `]`
  and `[` on the keyboard; saved into the photo's edit, undone by Undo
  (SPEC 7).

glitchRx took quarter turns in its 0.11.0.

##### The PWA's blurred top bar on iPhone (shared: the family) ●

Found with a test page on Phil's iPhone (2026-12-19): a top bar that is
part of the layout draws blurred on start in home-screen mode, and a
`position: fixed` one does not; nothing else tried helped, and a dialog
cleared it only for a while. Built on `fixed-top-bar`: the bar is fixed
and the shell keeps its row, empty, so nothing moves (pixel-identical at
390 and 1440 px). The family note is `~/.claude/patterns/pwa.md`;
glitchRx and scanRx take the same change.

##### The home-screen icon's background (photoRx's own) ●

Every photoRx build is on #1d2021 (checked 2026-12-19: both SVGs, the
manifest, the served PNGs, the Linux PNGs, the Mac icon's tile), as are
glitchRx's. Re-adding glitchRx to the home screen changed nothing, and
Phil let it go. libaraxia's files are #282828 (`~/.claude/patterns/app-icon.md`).

##### Small items (Phil, from regular use; photoRx's own unless noted)

- ● **The Toolbox heading** (on `quarter-turns`): always green, with the
  changed-tab dot when it holds a mask or opacity, and "· masks &
  opacity" after it, saying what it holds. To glitchRx too (below).
- ● The rest, merged from `small-items`:
  - **The working line in Edit, as glitchRx's:** it shows for every
    render and zoomed patch (`app.busy`) as well as while a photo opens,
    and the pills (export, ready, done, opening) step aside while a mask
    is painted, as glitchRx's do. glitchRx's "too heavy live" pill has
    no photoRx counterpart.
  - **Shift-click to deselect:** Shift on a photo already selected takes
    it out; the anchor stays.
  - **The film strip's handle** (desktops): a small tab centered on the
    strip's top edge, its chevron pointing the way the strip will go;
    remembered on the device. Phones have no strip, so no handle.
  - **The bottom bar, the same as glitchRx's** (Phil, 2026-12-19:
    everything glitchRx shows, laid out alike): the photo's size,
    upright ("at WxH" after a crop); on wide screens the format,
    16-bit, turned upright, ICC and file size, and a raw's settings in a
    few words; the render time with exact or approximate, on phones
    too; and `photorx X.Y.Z` at the right end, the running server's
    version. glitchRx moves its version tag to match (below); its
    "remembered" and "too heavy live" have no photoRx counterpart.
  - **The version in `systemctl --user status photorx`:** the unit is
    `Type=notify` and the server sends `READY=1` and `STATUS=photoRx
    X.Y.Z, serving <library>` once listening, again after a restart in
    place (`notify.rs`, no new crate). The desktop app's own unit text
    is the packaged file's, so it follows. glitchRx copies it (below).
- ● **The add tab on the desktop** (merged from `desktop-add-tab`; Phil,
  2026-12-19): the phone's add tab on the steps
  panel's right edge in place of the tool rail, which is cut. A mouse
  resting on the edge brings it out (hover intent, 120 ms) and it goes
  back 1.2 s after the mouse leaves; the plus and the groups are clicked.
  The tools row stays over the panel; the screen dims as on a phone. No
  options round: it is the phone's layout. glitchRx copies it (below).

#### 0.17.1: the family's depth ✓ released 2026-12-22

- ● ScanRx's look (`~/.claude/patterns/depth.md`), with one folder list and
  one window head. How it behaves is SPEC section 7.
- ● Edit mode, the Toolbox and the group panel as glitchRx 0.11.2's, on
  `rx-ui`'s first components (0.2.0 to 0.2.2); scrolling areas as wells; the
  Raw toolbox's header stays put; the depth on the site.
