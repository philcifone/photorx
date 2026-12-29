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

#### 0.18.0: solid ground, and masks ✓

Phil, 2026-12-22: fewer, bigger releases. A release is several finished
pieces of work, each its own branch, merged to `main` when done and
tried there; the version goes out when Phil says. A bug that bites in the
meantime can still get a small fix release of its own. Two parts, in
this order:

1. [Engineering](#part-1-engineering)
2. [Masks, and duplicating a piece](#part-2-masks-and-duplicating-a-piece)

##### Part 1: engineering

Apart from the two-windows fix, which comes first, nothing in the app
looks or works differently, and every render and export stays byte for
byte the same. From the senior-engineer review (Phil, 2026-12-15), the
same one glitchRx had. Most of it is shared with glitchRx's engineering
(its 0.11.3 section), and both CHANGELOGs say so. None of it needs `rx-ui`
or a new shared crate.

**Both apps at once**, in two sessions, each piece built in one and then
copied:

- photoRx builds: Surviving a panic, Migrations, the `raw` fuzz target.
- glitchRx builds: Logs, the release check, the fuzzing setup with its
  `decode`, `peek`, `project` and `setlist` targets.
- Each fixes its own two windows, after ScanRx's.
- Then each takes the other's. Fuzz one app at a time (one core). If
  fuzzing changes `glitchrx-core`, glitchRx tags first and photoRx pins
  that tag.

- **Problem.** One file that makes a reader panic can quietly stop the
  server's background work until it is restarted: the scan and the
  header pass (EXIF, keywords from files and sidecars) run on threads of
  their own, and a panic there leaves their "running" flag set for good,
  so new photos stop appearing and nothing says why. A panic while the
  database lock is held poisons it, and every request after that fails;
  the process lives on, so systemd's `Restart=on-failure` never fires.
  Nothing records what happened anyway: the server prints a startup
  banner and about forty loose `eprintln!` lines, with no request, timing
  or error record. The package's tests have never been run the way the
  PKGBUILD runs them (CI downloads the raw fixtures first), which is how
  glitchRx 0.10.1's package failed. And every file in the library is read
  by parsers (rawler, kamadak-exif, and hand-written RAF, CR2, PSD, XMP
  and `.phrx` readers) that only ever see well-formed test files.
- **Done looks like.** A file that crashes a reader is skipped and
  logged, and everything else carries on. `journalctl --user -u photorx`
  (or the desktop app's log file) says what the server did, how long it
  took and why anything failed. A release cannot be tagged whose package
  will not build. Each file reader has spent hours being fed mangled files
  without crashing, hanging or running out of memory. A schema migration
  cannot lose the database.
- **Must keep.** The invariants (SPEC 2): the library's files are never
  changed, no network calls, logs stay on the machine. The token never
  appears in a log. The CLI's own messages (not `serve`) stay as they
  are: they are its output, not logs.
- **Out of scope.** Browser tests of the UI; crash reports sent anywhere;
  sandboxing the systemd unit (exports may go to any folder, which
  `ProtectSystem=strict` would have to list).

###### Surviving a panic (shared with glitchRx)

● Built (branch `engineering`), in `sound.rs`: glitchRx copies that. What
it found: a header reader's panic also made the pass repeat the same batch
forever, and an export that panicked blocked every later one.


- **The background threads.** The scan and the header pass reset their
  "running" flag in a guard dropped on the way out, panic or not, so the
  next change on disk starts them again. Each file is read inside
  `catch_unwind`: a file that panics is logged (path, what panicked) and
  skipped, and the pass goes on. It is not retried every run: its
  fingerprint is noted as unreadable until the file changes.
- **The database lock.** One helper (`st.db()`) takes the connection's
  lock and recovers it if poisoned (`PoisonError::into_inner`): SQLite
  rolled back the half-done transaction when it was dropped, so the
  connection is sound. The 61 `lock().unwrap()`s in `api.rs` go through
  it; the other mutexes get the same treatment where a panic can reach
  them.
- **Requests.** A panic in a handler answers 500 instead of dropping the
  connection (tower-http's `CatchPanic`, as glitchRx plans); work in
  `spawn_blocking` already answers 500.
- A test per case: a reader that panics on one file in a test library,
  the rest still indexed; a poisoned lock, the next request answered.

###### Logs (shared with glitchRx)

● Built (`crates/photorx/src/logs.rs`, from glitchRx's), and in SPEC 3.1
and the README.

- **`tracing`** (`tracing` and `tracing-subscriber` with `env-filter`),
  replacing the server's `eprintln!`s, with the same levels, fields and
  layout as glitchRx's, so the family's logs read alike.
- **Local only.** Logs go to the machine's own journal or a file in the
  user's own folders, and nowhere else: no telemetry, no crash reports,
  no metrics, nothing sent to Phil or anyone (SPEC 2, no network
  calls).
- **What is logged, at info:** the start (version, address, library,
  data folder, whether a token is set), requests that failed (4xx and
  5xx) or took over a second (method, path without its query, status,
  milliseconds; every request only at debug, since a grid scroll makes
  thousands of thumbnail requests), a refused sign-in with the address
  it came from (at warn: the one thing worth knowing about the LAN),
  each scan (folders, files
  new, changed and missing, the time), the header pass, each export and
  render (the photo's size, the time), backups and migrations, files
  refused or skipped and why, settings that could not be read, the
  server stopping or starting itself again in place. At debug: cache
  hits and misses, thumbnails made, the paths opened, the watcher's
  events.
- **Never logged:** the token, the cookie, a URL's query string (the
  token rides in `?token=`), a photo's contents, and what Phil writes
  about photos (titles, captions, notes, keywords). File and folder
  names do appear, as paths. A test makes sure the
  token never reaches a log line. Already true of the banner: a token
  from a file or the environment is not printed.
- **Where it goes.** `photorx serve` writes to stderr, which systemd
  keeps in the journal under Keep running (`journalctl --user -u
  photorx`). The desktop app has no terminal, so it also writes a file:
  `~/.local/state/photorx/photorx.log` (`$XDG_STATE_HOME`), a new one each
  day and the last 7 kept (macOS: `~/Library/Logs/photoRx/`).
- **How much:** info by default; `PHOTORX_LOG=debug` (the `RUST_LOG`
  syntax, so `PHOTORX_LOG=photorx::scan=debug` narrows it).
- **Panics are logged** with where they happened (a panic hook through
  `tracing`).
- **Documented for users**, in the README's own section and SPEC: that
  nothing leaves the machine; where the logs are on Linux and macOS; how
  to read them (`journalctl --user -u photorx`, no sudo: a user service's
  journal is the user's own; the file is plain text, readable only by
  its owner); what is and is not in them; how long they are kept (the
  journal by the system's own settings, the file 7 days) and how to
  delete them.
- The startup banner people read in a terminal (the addresses, the
  library's mount, the token's note) stays as plain text.

###### The release check (shared with glitchRx)

● Built: `just package-check`, and a CI job on `main`.

- **`just package-check`:** builds and tests the way the package does,
  from a clean `git archive` of `HEAD` with no raw fixtures, `npm ci` and
  the web build, then the PKGBUILD's own test command (`cargo test
  --frozen --release -p photorx -p rx-develop -p rx-raw`). It catches a
  test needing a file that is not in git, and a `Cargo.lock` that does
  not match (`--frozen`). Run by hand at the review: it passes today
  (STATUS has the result); this keeps it so.
- Run in CI on pushes to `main` (a job of its own, beside the gate), and as
  a step in the release runbook before tagging. Neither runs for docs alone.

###### Fuzzing (shared with glitchRx)

● Built: the setup (`fuzz/`, `scripts/fuzz.sh`, `just fuzz`) and all five
targets. The first timed run, 15 minutes each (2026-12-22), found no bug.

- ● **The rawler memory bug:** a damaged header made rawler 0.8.0 ask for up
  to 32 GB, which ends the whole program. rawler's authors had fixed it on
  their side (12 November 2026) but not released it, so photoRx carries
  0.8.0 with that fix and two like it: `vendor/rawler/PHOTORX.md`, which
  also says when to drop it. Nothing to report upstream. rawler does not
  aim to survive every damaged file, and turns down changes made only for a
  fuzzer (its README), so what fuzzing finds there is guarded on our side,
  or fixed in our copy if it can end the program.

- **`cargo-fuzz`** (libFuzzer) targets in `fuzz/`, outside the workspace
  and the gate (it needs the nightly compiler, for fuzzing only):
  - `raw`: rx-raw's `probe`, `preview` and `develop` on any bytes
    (rawler underneath). rx-raw is photoRx's crate, so this target is the
    original glitchRx takes.
  - `decode`: `media::decode_reader` on any bytes (PNG, TIFF, WebP,
    AVIF, BMP) and the JPEG path through turbojpeg.
  - `previews`: the RAF and CR2 preview readers, the PSD reader, and the
    EXIF and dimension reads of the header pass. They still take a path:
    the target writes each input to a file in memory (`/dev/shm`), so
    nothing in the app had to change for it.
  - `xmp`: the keyword reader (`keywords.rs`, embedded XMP and
    sidecars) on any text, and the export's XMP embedding into JPEG, PNG
    and TIFF bytes it did not write.
  - `phrx`: `glrx.rs`'s readers (the zip, its manifest, the original and
    preview entries) on any bytes, likewise.
  The last four call `crates/photorx/src/fuzzing.rs`, built only for
  fuzzing; the app's code moved from `main.rs` to a library for it.
  The setlist and project formats are glitchrx-core's: glitchRx's
  `setlist` and `project` targets cover them for both apps.
- Each starts from the test fixtures, with a time limit per input
  (catches hangs) and a memory limit (catches a header that talks a
  reader into a huge allocation). `just fuzz TARGET [MINUTES]`.
- **What it finds gets fixed,** and the input that found it becomes a
  regression test in the normal suite, so the gate keeps it fixed with no
  fuzzing. **How it runs** (Phil, 2026-12-19: not the machine at full
  tilt for hours): one core, at the lowest priority (`nice -n 19`, so
  anything else comes first), a set time per target. A first run: 15
  minutes a target, about 75 minutes on one core of 16, started only
  when Phil says go. It needs the nightly compiler and `cargo-fuzz`,
  installed with Phil's OK. A crash inside rawler is
  caught: photoRx's side is that it cannot take the server down (above).

###### Small fixes from glitchRx

● Built: the smush line coming loose, crop ratios
on whole pixels, the phone's crop screen, the crop key's LED, and Secure
cookies.

###### Migrations (photoRx's own)

● Built (branch `engineering`); tried on copies of version 1, 2 and 5
databases.

- **A copy before every migration:** when an existing database is
  older than the build, `VACUUM INTO <data>/backups/before-schema-N.db`
  first (named outside the daily backups' pattern, so pruning never
  takes it), then migrate. A migration that fails leaves the database
  as it was (each step is its own transaction already) and says where
  the copy is.
- **Old databases with data in them:** a test fixture per past schema
  version (1 to 6), built once by the test from that version's
  migrations with rows in every table, then migrated to now: decisions,
  keywords and paths come through. Today migrations are only ever run
  on an empty database.

###### Two windows on one server (a bug, found in ScanRx: fix first)

○ **Problem.** Started a second time (a double-clicked `.phrx` while the
app is open, or the launcher), `photorx-desktop` opens a second window,
which joins the first one's server (`Source::Join` in
`crates/photorx-desktop/src/main.rs`). Close the first window and its
server stops under the second, which then fails every request ("Load
failed"), with nothing said. Keep running turned off in one window
starts a server there, which the other window then uses unawares; and an
export running on it is cut short when that window closes. Found in
ScanRx's copy of this app (its slice 14), where a preview was cut short.

● **Fix, as ScanRx did** (built, branch `engineering`; still to try in the
real app) (ScanRx's `crates/scanrx-desktop/src/main.rs`,
`second_start`): one app at a time on the default data
folder, with `tauri-plugin-single-instance` (2.4), registered first and
only when `--data` is not given, so a development copy still runs beside
it. A second start hands the running app its file (the `launch_file`
path, then the page's `photorx-launch` event, as macOS's open event
already does) and brings the window forward; the new copy quits. A
relative file argument is taken from the second start's own folder.

##### Part 2: masks, and duplicating a piece

▶ Phil, 2026-12-22. Shared with glitchRx throughout. The brief,
`docs/briefs/masks-and-pieces.md`, holds what was picked and what is still
open, and wins where it differs from this section.

- **Problem.** A stroke being painted is a flat red line: hardness,
  opacity and feather do not show until the finger lifts and the server's
  overlay replaces it, so it jumps. The eraser paints cream rather than
  taking red away. Beyond that, masks stop at hand-drawn shapes and
  brightness, and nothing can be lifted out of a photo and placed again.
- **Must keep.** Masks stay lists of editable parts, not images; the same
  mask lands the same in a preview, a zoomed patch and an export; setlists
  from before open and render unchanged.

###### Where each part lives

- **Engine: `glitchrx-core`**, as now (`mask.rs`). New mask kinds and the
  duplicating step are built in glitchRx's repository, tagged, and pinned
  here.
- **Screen: `rx-ui`** (0.3.0): the painter, the mask screen, the list in a
  step's Toolbox, and the mask drawn in the browser. Each app's store is
  passed to them as `host`.

###### Order of work

1. ✓ **Here, with `rx-ui` linked:** the mask tools in `rx-ui`, with the
   live brush, cursor, mask views and mask screen (no engine or format
   change). Merged; `rx-ui` 0.3.0 is tagged and pinned.
2. **glitchRx:** pin the same tag, delete its copies, wire the shared ones
   to its store. Then the engine work below, and a glitchRx tag. The new
   setlist version lands well before 1.0.0 makes the formats official.
3. **Here:** ✓ `glitchrx-core` pinned to `core-v0.12.0-alpha.2` and merged:
   everything it added kept, turned and rendered. Its tag
   for release is `v0.12.0`: move the pin before 0.18.0. ✓ Collage's
   controls and Refine, in `rx-ui` 0.5.0. ✓ The other mask tools, in `rx-ui`
   0.6.1, pinned here. ○ glitchRx moves its pin.

   Anything that will join two setlists (presets, pasting edits) must renumber
   the named masks and pieces, as `rx-ui`'s `joinLists` does.

###### The brush and the overlay (screen only)

✓ Built: the live mask, the cursor, views and colors, the magnifier, the mask
screen, leaving a mode, shapes staying on the photo (SPEC 15.2).

###### New in the mask engine (a new setlist version)

These say *where* a step shows, so they are parts or settings of a mask,
not effects.

- ✓ **Refine edge:** a rough mask follows the photo's own edges (hair, a
  skyline), with a guided filter; no machine learning. The biggest gain in
  quality.
- ✓ **Color range:** tap a color, the mask follows it.
- ✓ **Flow, and pen pressure:** paint built up stroke by stroke.
- ✓ **Grow or shrink** a part's edge.
- ✓ **Loop:** a freehand outline, kept as a pen path.
- ✓ **Ellipse:** replaces Radial, which is only a circle.
- ✓ **A list of masks** for the photo, which any step can use.

###### Duplicating a piece (its own step)

Phil, 2026-12-22: collage, not repair. The original stays where it is, and
a copy of the piece is placed: doubling a figure, glitching only the
piece, or everything but the piece. It changes pixels, so it is a step.

- **The step is called Collage.**
- ✓ **How it works.** On the step's card: cut any number of pieces with the mask
  tools, then place copies of them. SPEC has the rest.
- ✓ **Glitching only the piece, or all but it:** a mask part, A Collage piece,
  that follows the piece when it is dragged. SPEC 15.2 has the rest.
- **Out of scope:** filling the hole behind a moved piece; pieces from
  another photo (Later, "Several photos in one window").

##### Small fixes, before part 2 is built

On branch `small-fixes`: speed, step numbers, fewer words, the delete
animation. What is left:

- ✓ **HSL's Lightness is too strong.** The softer one is in (Lighten: soft or
  flat); saved edits keep the flat one. Its strength is Phil's to judge.
- ✓ **Zoomed in, a masked step is slow.** 0.8 to 1.2 s a change on 26 MP, now
  0.02 s or less. Zone EQ and Dehaze themselves still take the whole photo
  (0.5 s), and a step below them does not.

##### A better default raw look, and a channel mixer

Merged.

- ✓ **Channel mixer**, a step in Color. It also serves black and white, and
  film looks.
- ✓ **The default raw look,** developing version 3 (SPEC 15.9): halfway between
  the old look and the strongest candidate. Old raw edits keep theirs.

##### The editor's top bar, a histogram, the Raw toolbox and UI tweaks

✓ The top bar and the histogram, picked on `docs/options/top-bar/` (1B, 3A,
4C, colors with a tap for brightness, lights for clipping), built and
merged.

✓ The Raw toolbox as cards, the edit pane in one color, the grid's keys
without wells, a smaller Done, opacity and masks out of the Toolbox, In and
Out one tap away, and glitchRx's top bar for mask mode. Picked on
`docs/options/raw-toolbox/`, and merged.

- ✓ **Every slider on one line,** as the Raw toolbox's are, in the step cards,
  the mask screen and the export sheet.

#### 0.19.0: importing a card, one mask tool, black and white, and film looks ✓

The second big release, in phases. Each is one branch, `0.19.0-phase-N`, one
commit per feature, merged when Phil says so. A phase with new screens starts
with its brief and options round.

- ✓ **Phase 1: import and small tools.** Merged.
- ✓ **Phase 2: [one mask tool](#one-mask-tool)**, in glitchRx too. Merged. With it, the
  Canvas row becomes a card, like Steps, where no Raw toolbox is beside it.
- ✓ **Phase 3: [black and white](#black-and-white).** Merged. Brief:
  `docs/briefs/black-and-white.md`.
- ✓ **Phase 4: [film looks](#film-looks).** Merged.
- ⏸ **Phase 5: [HSL ranges](#hsl-ranges).** Postponed, not in 0.19.0.
- ✓ **Phase 6: [text](#text) and [canvas](#canvas),** in glitchRx too. Merged. Brief:
  `docs/briefs/text-and-canvas.md`.
- ✓ **Phase 7: finishing.** The words about import, and the release.

Not in this release: several photos in one window (with copying steps and masks
between photos), and compare over a whole burst. Both are further down.

##### One mask tool

✓ Phil, 2026-12-26; both apps. Brief: `docs/briefs/one-mask-tool.md`. Today a
Collage's outlines go into Masks by themselves and a step's own mask only
when saved, so the card turns up only on photos with a Collage or a saved mask.

- **One mask mode**, whoever opens it: a step, a Collage, Canvas or the
  Masks card. Every mask made goes into Masks, named after its step at first.
- **Who asked decides where it goes**, never the name, which can change
  before it is saved: a step's request applies the mask to that step, a
  Collage's makes a cut, Canvas's or the card's only adds it to Masks.
- **A card's mask tools stay** much as they are, and open that mode.
- **Masks is a card, not a step**, above the Steps heading. Hidden until the
  photo has a mask, or the Canvas mask key is pressed.
- **Canvas:** the Raw toolbox takes 3 keys' width, not 4, and a mask key
  (Lucide's `venetian-mask`, a glow key) goes to the right of Zoom.
- **A duplicated step shares its mask**; changing it changes both. Renamed
  from a step and saved, it is a new mask, for that step alone.
- **A deleted step's mask stays** in Masks.
- The format has it already (a step's part can be `shape = "mask"`), so this
  is mostly the page. Old edits open as they were.
- **Color and brightness parts** keep their switch in Masks, to read the picture
  as it reaches the step.
- **The confirm in place** (rx-ui's `ConfirmKeys`: the key turns into what it
  would do for 5 seconds), on the mask screen's trash can since 0.18.0. Find
  the other places for it, Cancel keys among them; Phil picks.

##### Black and white

○ Phil, 2026-12-08 and 2026-12-22. A detailed black and white area, which
must work really well on **scanned black and white film** (scanRx's
`.snrx` positives and older scans), not only on color photos made gray.
Brief and options round first, tried on Phil's own scans.

- **A new Toning step has no tone.** Saving your own settings over a toner ("Save
  as Sepia") is an idea for later, not planned.
- **A scan is already gray**, so Conversion does nothing for it. Tone and
  toning carry the film side, and get the most care.
- ✓ **Tone by zone** (Print): the Zone System (zones 0 to X) and paper grade (0 to
  5), in a darkroom's words. Reuse Zone EQ's engine and Curves where they
  fit rather than build a second one.
- ✓ **Toning:** split toning for shadows and highlights, with darkroom
  presets (selenium, sepia, platinum, cyanotype) and a paper base tint.
- ✓ **Conversion** (Gray Mix), for color photos: a mixer (how bright each color
  becomes in gray) with presets: lens filters (red, orange, yellow, green,
  blue), film responses (panchromatic, orthochromatic, infrared-like;
  could follow Ilford's and Kodak's published spectral sensitivity
  curves), and a manual per-hue mode.
- Film grain exists already, under Effects; real film has its
  own, so it is never added unasked. Check Sharpen and noise on scanned
  grain.

#### The tool list on a gray picture

✓ Every tool stays in the list. A color tool below the step that took the color
out, where it does nothing, has a key to move above it (SPEC 15).

##### HSL ranges

Postponed: ROADMAP, "Postponed".

##### Film looks

✓ Built. Presets that give similar pictures a similar
result, as VSCO's do. Brief: `docs/briefs/film-looks.md`. Left for later: quick
toggles (faded, warmer, grain), and renaming a look in place.

- **Why a saved edit drifts from photo to photo:** it holds that photo's own
  corrections (white balance, exposure, white and black point) along with the
  look, and hue moves aimed at the colors that photo happened to have.
- **So a look leaves correction out.** Correct the photo first, then apply the
  look on top: tone curve, tint by brightness, broad and gentle color moves,
  detail, grain, with one strength slider.
- **Tested on a set,** not one picture: daylight, shade, tungsten, skin,
  foliage, sky, high and low contrast.
- **What Phil wants in the options round** (his words, sorted), shown on his own
  photographs:
  - **Retro ones most of all**, instant film and faded prints. He remembers a
    "Polaroid 69 something" (probably 669 or 690) and an "S79" of VSCO's (not
    identified), with a cool blue and orange look.
  - **Many color ones:** film simulations, and plain everyday ones too.
  - **By subject:** nature and outdoors, a little high key, warm, with warmer
    greens; night, with rich shadows, punchier colors and some color balance.
  - **One or two general black and white ones,** no more.
  - **Not a wall of variants** (VSCO's ++ and --). One general preset, and perhaps
    quick toggles for such variations: nice, not needed.
- Joining a look's steps to an edit renumbers named masks and pieces
  (`rx-ui`'s `joinLists`).

##### Text

○ Phil, 2026-12-27; both apps. A step that puts words on the picture.

- **Typed in the step's card.** On the picture, a drag only moves the text box.
- **Markdown** in what is typed. The round settles how much of it: bold, italic,
  headings and lists at least.
- **Size, line spacing and justify,** with keys that show what they do. No other
  effects yet.
- **A handful of good open fonts:** classic, professional, graphic, creative, and
  Phil's own. The contact sheet's ten are in the binary already, with the code
  that draws them.
- **Color** by the usual picker: hex, sliders, picked from the photo.
- **The photo through the letters:** inverted inside them, or very dark. Proposed:
  letters are a shape a mask can be made of, so any step, group or look works
  through them, and the Text step is the same letters filled with a color. The
  text is kept once and stays editable in both.
- **To settle:** masks are `glitchrx-core`'s, so letters as a shape start there;
  a project must look the same later, so a font it uses may not change under it.

##### Canvas

○ Phil, 2026-12-27; both apps. A border round the photo, and shapes on it.

- **On the crop screen:** Straighten, a single slider, moves into Crop, and Canvas
  takes its tab, beside Perspective.
- **The crop frame can go past the photo.** The size shows at all times as it
  changes, "Y in x Z in, X dpi", in inches or centimeters, and can be typed.
- **Background color** can be chosen.
- **Shapes,** drawn with the mask tools, in a tray. Picked, one shows its usual
  options and its color: fill, border, gradient.
- **Below the photo too:** a switch hides the photo, to draw under it.
- **More crop ratios,** for film: 3:2 (35mm, 6x9), 4:3 (6x4.5, 6x8), 7:6 (6x7), 2:1
  (6x12), 17:6 (6x17), 65:24 (XPan), and 7:5 for prints. Crop has 1:1, 5:4 and 16:9.
- **To settle:** steps work on the photo, before the crop, so what is on the border
  is outside them. The round says what text and shapes there belong to, and
  whether steps reach them.

#### 0.20.0: a library inside a library shares its index ✓

A release of its own. Built from `docs/briefs/shared-index.md`; the page's
options are in `docs/options/library/`.

- A library in a folder of another (`photography/ALL UPLOADS` in `photography`)
  becomes a view of the top one's database: the photos whose path starts with
  that folder. Flags, stars, keywords and edits made in one show in the other,
  and opening it needs no first scan.
- The databases there are today are merged once, after a backup of each.
- A page for adding a library: choose the main folder, exclude before the first
  scan, then make folders inside it libraries too.
- Remove a library without losing its marks. Forgetting them is a separate choice,
  out of the way, and leaves a marks file that restores everything.
- A folder renamed on disk is followed without opening its photos, and its
  settings follow it.
- Libraries in the pull-down menu (a key in the bar on a desktop), to switch.
- Connected drives (NAS shares, USB disks) in the folder browser by themselves, for the
  library and for exports, as is the open library.
- A library whose drive is not there stays open: its stars and edits are there, nothing
  is marked missing, and it goes on once the drive is back.
