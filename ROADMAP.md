# Roadmap

Where photoRx is going. Each coming version gets a section saying what
goes in it, and that section is the plan it is built from. Once a version
ships it leaves this file: what changed is in `CHANGELOG.md`, `SPEC.md` is
updated to match, and the plan moves to `docs/archive/build-plans.md`
(phase 0 to 0.15.0 are there). Each feature still goes through
`~/.claude/feature-design.md` (brief, options round, slices) when its turn
comes.

Legend: ✓ done, ▶ in progress, ○ planned, ⏸ postponed (kept, no date).

## 0.16.0: groups and smush, from glitchRx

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

## Left from shipped releases

Open items that came up during a release and did not ship with it; the
release's full plan is in `docs/archive/build-plans.md`.

- ○ **macOS: the desktop app built and tested on a real Mac** (from
  0.15.0; Phil, 2026-12-06: "like glitchrx has"), following glitchRx's
  `docs/macos.md`: a `docs/macos.md` of photoRx's own walked top to
  bottom on a Mac. The app draws with WebKit there, so the grid's pinch
  and sweep, the editor's stage gestures (masks, Retouch's spots, Draw
  lines) and the crop screen get a pass in Safari's engine. Sending a
  build to a friend without the Apple Developer Program: the first-open
  warning, Open Anyway or `xattr -dr com.apple.quarantine`. Signing and
  notarization only for a wider release. Kept in sight (Phil, 2026-12-07:
  "not park worthy"). Next on a Mac: `just check` again, then the desktop
  crate's `PR_SET_PDEATHSIG` guard (`docs/macos.md`, section 2).
- ○ **Compare over a whole burst** (from 0.5.0): compare walks a burst two
  frames at a time, but nothing shows the run as a whole. A strip of the
  burst's thumbnails under the two panes, the kept frame and the current
  pair marked, tap one to bring it in. Likely the same strip edit mode
  uses to move between photos.
- ○ **Corners** (from 0.6.0, deferred): four-point perspective, a mode on
  the crop screen that would set the frame's same three values.
- ○ **Opening on a slow network** (from 0.6.0): the loupe waits up to
  1.2 s for its sharp picture, the photo sinking meanwhile; still a
  little awkward.
- ○ **Changing folders on a slow network** (from 0.6.0): after 0.4 s the
  old folder clears to "Loading...", then thumbnails fill in. Likely fix:
  keep the old view with a small loading sign until the first screenful
  is ready.
- ○ **Revisit: keywords on stacks** (from 0.9.0). The selection sheet
  changes the shown file of each stack (a RAW+JPEG pair, D-22) or burst,
  not every file, as flags do; Phil, 2026-12-05: "fine for now, but that
  might be a revisit".
- ○ **To bring to glitchRx** (from 0.6.0 and 0.8.0; photoRx says when to
  switch):
  - The crop screen's whole-pixel ratio fit, and its full-screen phone
    layout (glitchRx's own code; any time).
  - `CropTool`'s optional hooks (D-58), unused by glitchRx until the next
    item.
  - The geometry modes and ruler dials (`GeometryTool`, `Ruler`), once
    glitchRx runs rx-develop's warp, from a photoRx tag.
  - The `[frame]` table (D-59): glitchRx's setlist reader learns it with
    the warp, so a setlist from photoRx keeps its turn and tilts there.
  - The note on masks, once Phil has used them (the intersect jump in the
    list is a candidate; Phil, 2026-12-05: "leave it for now").
  - glitchRx opening projects from its library the same way photoRx does.
  - Offered in earlier handoffs, not yet in glitchRx's CHANGELOG (check
    there first): the soft-patch fix (its `cropKey` has photoRx 08b6e86's
    bug), the Lighting step (rx-develop `tone.rs`), and rendering zoom
    patches by region (photoRx `edit/part.rs`).

## Alongside, any time: in step with glitchRx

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
