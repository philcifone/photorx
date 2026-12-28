# Roadmap

Where photoRx is going. Each coming version gets a section saying what
goes in it, and that section is the plan it is built from. Once a version
ships it leaves this file: what changed is in `CHANGELOG.md`, `SPEC.md` is
updated to match, and the plan moves to `docs/archive/build-plans.md`
(phase 0 to 0.15.0 are there). Each feature still goes through
`~/.claude/feature-design.md` (brief, options round, slices) when its turn
comes.

Legend: ✓ done, ▶ in progress, ○ planned, ⏸ postponed (kept, no date).

## 0.19.0: importing a card, one mask tool, black and white, and film looks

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
- ○ **Phase 7: finishing.** The website and README say "No import": new words. Then
  the release.

Not in this release: several photos in one window (with copying steps and masks
between photos), and compare over a whole burst. Both are further down.

### One mask tool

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

### Black and white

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

### HSL ranges

⏸ Postponed: Hue EQ does the job without the artifact. The idea: tapping a color dot
opens a hue strip with that color's range on it, to widen, narrow or move.

What makes the artifact, on a 16-bit scan of grass with Greens and Cyans turned -77:

- **The range's edge.** Greens fades in from 75 to 105 degrees, and grass sits at 90 to
  105. Where a turn is larger than the fade (30 degrees), neighboring hues swap
  places: 24% of the neighboring colors compared, seen as rims round leaves.
- **HSL's own wheel.** With the edge moved off the grass the rims go, but the greens
  spread 1.8 times as far apart (red, brown and green). In OKLCh, Hue EQ's wheel, they
  stay together (1.1).
- **Not** two dots meeting (seamless when their values match), low-color pixels, or JPEG.

If it comes back: ranges measured and turned in OKLCh, in a new version of glitchRx's
`hsl`, with older steps kept on today's arithmetic.

### Film looks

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

### Text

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

### Canvas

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

## 0.19.1: gradients and flips, from the tools already there

Phil, 2026-12-28; both apps. One tool for each, used everywhere it fits.

- ○ **A gradient wherever there is a color:** text and the canvas's background, as
  shapes have it now. The fill part of `rx-ui`'s `ShapeCard` (none, color, gradient,
  its far color and its turn) becomes a piece the three share; in the engine, `shape.rs`'s
  gradient, which `text.rs`'s `paint` already takes.
- ○ **Flip, left to right and top to bottom:** text, shapes, a gradient's direction, and
  masks. The key and the arithmetic are Collage's, which has left to right only; top to
  bottom is that and half a turn. A mask's drawn parts are mirrored where they lie;
  parts that read the photo (color, brightness) have nothing to flip.
- **To settle:** a mask flips about its own middle or the photo's; where the two keys go.
- A gradient on text or the background, and flipped text, are saved in the setlist: a new
  version of it, so a new `glitchrx-core` tag, then `rx-ui`, then both apps.

## 1.0.0: the file formats made official

The goal everything before it works toward: `.phrx`, with glitchRx's
`.glrx` and scanRx's `.snrx`, published as official formats. The plan is
in glitchRx's `docs/roadmap.md`, 1.0.0.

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
- ○ **To bring to glitchRx** (photoRx says when to switch):
  - **The group tray** (`rx-ui` 0.11.0): by itself with the pin. Holding a group's
    header for Edit mode needs `lift` on `GroupPanel`, and `onstill` to select all
    of a held group (photoRx `JamGroupPanel.svelte`, `StepEditList.svelte`).
  - **In glitchRx 0.11.1**, to stand where photoRx 0.17.0 does:
    - Zoom: load around the view, from `rx-ui` v0.1.0's `tiles`
      (`docs/briefs/zoom-prefetch.md`; photoRx `ZoomStage`, `web/src/lib/zoom.ts`).
    - The upgrade of jams kept in the browser: glitchRx's `upgrade()`
      takes an unversioned jam as current, so one kept from before 0.11.0
      with `tones`, `range` or `channel` does not move into its tabs
      (photoRx `web/src/editor/lib/upgrade.ts` and its test; jams saved
      with their version).
  - ✓ `rx-ui`'s shared editing pieces: on glitchRx's branch `edit-mode`.
  - **The magnifier** (`rx-ui` 0.9.0): its Settings switch reads
    `tool.magnifier`, which was `magnify`, and is on by default; its words
    should cover more than brushes. The crop screen gets it by itself.
  - **The Steps heading** (`rx-ui` 0.9.0): bigger, with a line to its keys, by
    itself; pass `StairsMark` as `ListBar`'s `Icon`, and give the Canvas heading
    `EaselMark` and `.title-line` (photoRx `PhotoTools.svelte`).
  - **The save format setting** (photoRx SPEC 15.6).
  - **Color noise**, with the pin to photoRx's `v0.19.0`: `rx-raw`'s default is
    then version 4 (3's look, color noise cleaned at 25), and
    `Develop::color_noise` is an `Option`: none is the version's own, a 0 is
    written (`app.rawHome`, `RawInfo::color_noise`). The five points under "The
    raw look" hold, with 4 for 3. Sharpen and noise has the slider by itself.
  - **The lens on the photo**, held out of the zoom key (photoRx `Lens.svelte`,
    `lens.ts`).
  - **The Steps bar staying put** beside the add tab and in Edit mode, as the
    Canvas card does there now: `.clear` on `.head` too, with its margin and
    padding gliding together, or its keys jump (photoRx `StepStack.svelte`).
    Its Canvas card's rule stops at `:not(.editing)`: check that it does not
    jump as Edit mode opens.
  - **Sharper cards:** `--radius` and `--radius-lg` at 8 px, a new
    `--radius-window` at 14 for dialogs and the phone's sheet, and the cards
    with their own 10 or 12 px moved onto them (photoRx `app.css`,
    `depth-photorx.css`, which also has the dragged card's).
  - **Step numbers after Unsmush:** `stepnames.ts` counts the smush's steps
    and repairs twins (photoRx `stepnames.ts`, and `numberSteps` in
    `app.svelte.ts`).
  - **The picture staying put as it sharpens, to check there:** `Raster::resize`
    cuts at whole pixels, which moved photoRx's picture by up to a third of a
    pixel between the quick and the sharp render. glitchRx shrinks with the
    same function for both. photoRx's cure is `media::shrink_exact`; there it
    must not touch exports or work sizes, which are fixed to the byte.
  - **Zoomed in, only the part on screen** (photoRx `edit/part.rs`), masks,
    groups and Collage included, and the parts kept between changes
    (`edit/parts.rs`).
  - **`rx-ui`'s next feature release**, after photoRx 0.17.1 and glitchRx
    0.11.2: the dropdown rule into `depth.css`, `hold.ts` (one file but for a comment), the shared
    colors, fonts and base styles, then the add tab with `edgetab.ts`
    (glitchRx's copy differs, and is reconciled then) and the top bar.
  - **The stretched photo** after a crop or an undo: its `Preview.svelte` puts
    the old render in the new crop's shape too (photoRx `shownCanvas` and
    `standIn`).
  - **The step's on/off key** (Phil, 2026-12-23): the switch on a step's
    header as a hardware key on its side, a light and no symbol (photoRx
    `StepCard.svelte`, `.hk` and `.led`). A group's switch is in `rx-ui`'s
    `GroupPanel`: change it there once, for both apps, in its next release.
  - **The add tab's room** (Phil, 2026-12-23): the top cards keep their width,
    and the tab leaves before it reaches them (photoRx `clearsTop` and
    `crowdsTop` in `edgetab.ts`, `EdgeTab.svelte`, `StepStack.svelte`).
  - **Its bottom bar, opened, as an idea** (Phil, 2026-12-23): not photoRx's
    metadata editing, which stays out of glitchRx, but its own readings:
    render times, what the engine is doing, some facts about the image. A
    brief and an options round there first (photoRx `BarLine.svelte`,
    and the drawer in `Editor.svelte`).
  - **The raw look, with the pin to `v0.18.0`** (SPEC 15.9): `rx-raw`'s
    `Develop::default()` is then version 3, so before moving the pin:
    1. a project or setlist without `[develop]` reads as version 2, never the
       default (photoRx `edit/develop.rs`, `UNRECORDED` and `of`);
    2. a page that sends no version means 2 (`dto.rs`, `current_develop`);
    3. a raw opened fresh gets `{version: 3}` and keeps it while nothing else
       is set (`EditBody::developing`, `fromSaved`, `developSet`);
    4. the original, held, uses the edit's version (`develop::as_shot`);
    5. check it by rendering old projects before and after: the same bytes.
  - **The add tab:** `hoverscroll.ts`, no Type heading, its own groups in two
    halves (Sound, Picture), and the pressed-in open group Phil picks.
  - **The Channel mixer,** with the same pin: `rx-develop`'s `channelmixer`.
  - **In glitchRx's roadmap already** (its 0.11.3 and 0.12.0):
    - `CropTool`'s optional hooks (D-58), unused by glitchRx until the
      geometry modes.
    - The geometry modes and ruler dials (`GeometryTool`, `Ruler`), once
      glitchRx runs rx-develop's warp, from a photoRx tag; with them the
      `[frame]` tilts (D-59: glitchRx 0.11.0 reads `turns` and refuses
      tilts).
    - glitchRx opening projects from its library the same way photoRx
      does.
    - Offered in earlier handoffs, not yet in glitchRx's CHANGELOG (check
      there first): the soft-patch fix (its `cropKey` has photoRx
      08b6e86's bug), and the Lighting step (rx-develop `tone.rs`).
    - Still on hold: the note on masks, once Phil has used them (the
      intersect jump in the list is a candidate; Phil, 2026-12-05: "leave
      it for now").
  - ✓ Taken in glitchRx 0.11.0: the Toolbox heading, the fixed top bar
    (scanRx still to take it; `~/.claude/patterns/pwa.md`), the bottom
    bar, the add tab on the desktop (hover intent), the version in
    `systemctl status`, quarter turns, and the tabs. The film strip's
    handle has no counterpart (glitchRx edits one photo).

## Alongside, any time: in step with glitchRx

Phil, 2026-12-05: the two apps grow parallel rather than opening each
other's files (D-65).

- ○ **The shared crates and UI package** (D-9): the server shell, token
  auth, design tokens and the UI kit first; then the editor and masks,
  copied today from glitchRx (D-50, D-64), so a fix lands in both.
  How: CLAUDE.md, "The family" (three repos, crates and `rx-ui` pinned
  to tags). `rx-ui` holds the zoom prefetch's tiles and, from 0.1.1,
  `depth.css`.
  - What could move to `rx-ui`: the web's `RX-UI:` comments (`just
    shared` in `~/coding/scanrx`). The mask tools go in 0.18.0.
  - Rust, not `rx-ui`: the server shell, token auth and embedded assets,
    as a shared crate.
- ▶ **Zoom: prefetch around the view** (Phil, 2026-12-19; shared,
  photoRx builds it first). Built in photoRx 0.17.0 on `rx-ui` v0.1.0's
  `tiles` (`docs/briefs/zoom-prefetch.md`); glitchRx's side left. Both apps render only the part of the photo
  on screen when zoomed in (photoRx's `edit/part.rs` and `ZoomStage`,
  glitchRx's `Preview` patch): the first zoom stays first, as sharp and
  quick as it is now. New: the zoomed picture is cut into tiles, as maps
  are; the tiles on screen render first, then the ones around them in the
  background, at the lowest priority, nearest first, stopped by any edit
  or a new zoom. Panning shows tiles already made and asks only for the
  missing ones. How far out: about half a screen each side to start
  (four times the pixels); the whole photo at 100% is a full render.
  Then to glitchRx with its notes.
- ○ **UI improvements made in one app go to the other**, noted in both
  CHANGELOGs as now.

## From scanRx

scanRx (`~/coding/scanrx`, projects `.snrx`) is the family's film
scanning app; its ROADMAP's "To bring to photoRx" is the list on its
side. Each needs a brief here when its turn comes.

- ○ **Linear output from `rx-raw`**: demosaiced, camera color, no tone
  curve or look, so scanRx can open copy-stand raws of negatives. First
  of these: scanRx waits on it, and it is rx-raw's own API with nothing
  in photoRx's screens, so it can ride any release (a photoRx tag that
  scanRx pins).
- ○ **Showing negatives as positives** in the grid and loupe, with
  scanRx's `rx-film`: for loose negatives (older scans, copy-stand raws),
  not `.snrx`, which carries its positive. The one item here that adds
  `rx-film` as a dependency. Opens the question of how photoRx knows a
  file is a negative.
- ● **Opening `.snrx`**: shipped in 0.17.0.
- ○ **Its folder picker** (glitchRx's, which scanRx reuses), for
  Import to choose where the copies go.
- ○ **Hardware keys (LEDs) for settings, as scanRx's: Phil's call,
  setting by setting.** Nothing starts until he names one. (The keys
  themselves came with 0.17.1; the color labels' circles glow as the LEDs
  do.) For reference: `~/.claude/patterns/keys.md`, and scanRx's
  `NamingDialog.svelte`.

## Postponed

- ⏸ **Import a folder already on the disk** (from 0.19.0, Phil, 2026-12-28: useful, not
  a priority): one outside the library, such as an old drive, through the card's window,
  which skips photos already here and checks each copy. A folder put into the library
  needs no import. `docs/briefs/card-import.md`, slice 5.
- ⏸ **Smart collections**: saved filters. Phil's name for the button: "Save
  this view", at the right end of the filter row. Parked by Phil,
  2026-12-01: exports cover it for now; core culling first.

- ⏸ **Print** (Phil, 2026-12-05: postponed from 0.12.0):
  - **Print profiles:** a print-size export converted to a paper profile
    (ICC) for the printer and paper used. The sizes themselves are built, with
    text and canvas (0.19.0 phase 6).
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

- ○ **Copy edits to many photos** (see "Copy and paste steps" below).
- ○ **Wider color**: export in Display P3 or a wider space, profile
  embedded.
- ○ **Soft proofing** with a paper's profile (with the print work, postponed).
- ○ **LUTs** (`.cube` files) as a step.
- → **Vignette and grain, spot healing and lens corrections**: moved up
  to 0.13.0 (Phil, 2026-12-05).
- ● ~~A detail equalizer~~: built in 0.10.0 as Detail EQ.

## Later, in no set order

- ○ **Editing what is inside a `.glrx`** (possible, beside 1.0.0's formats, not
  chosen): open the original with its jams as steps, saved as a new `.phrx`.
- ○ **Unsaved changes to a `.phrx`** (Phil, 2026-12-23; small, projects
  only, never photos, whose edits live only in the database). Changes to a
  project are held in the database until they are saved to its file (SPEC
  15.3). Two parts; look, place and wording are Phil's:
  - **A quiet sign** that a project has changes its file does not: Phil's
    idea is a dot by the save or export icon. The database already knows:
    the project has an edit, and it differs from what was last written.
  - **A question instead of dropping them**, only when the file was also
    replaced by another version (`db::follow_project`,
    `db::project_written`): "This file was changed somewhere else. You also
    have changes here that aren't saved to it." Open the file, or Keep my
    changes; both are kept until one is chosen.
- ○ **A development copy of the desktop app beside the installed one:**
  glitchRx's `instance_name` (`crates/glitchrx-desktop/src/main.rs`), a
  D-Bus name from the settings folder. Today the second hands over to the
  first.
- ○ **Projects with originals over 1 GB** (Phil, 2026-12-19: photoRx
  should take a 4x5 scan's positive, about 1.2 GB). Today saving such a
  project is refused with a message (SPEC 15.5). The cap is glitchRx's
  `project::MAX_ORIGINAL`, which photoRx's `.phrx` reader borrows. Since
  glitchRx never opens a `.phrx`, photoRx can raise its own cap without
  glitchRx; glitchRx raises its cap only if it wants the same for
  `.glrx`. Mind the memory: the positive, its decode and the packed
  project are each in memory at once.

- ○ **Several photos in one window, in both apps** (Phil, 2026-12-09; a
  big feature, kept in parity with glitchRx). Starts with a single-instance
  plugin, so a second double-clicked file reaches the running app (D-86's
  gap on Linux), and a tab for a second image in the one window. A
  glitchRx effect already brainstormed needs a second image. Then, built
  on it: copy a mask from one photo to another, copy a step (a jam) from
  one to another, and placing a piece from one photo in another (within one
  photo: 0.18.0).
  Note only; a brief of its own when it comes.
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
- ○ **A beta server** for friends and testers, in its own container with nothing personal, for photoRx and glitchRx alike (Phil, 2026-12-01). Needs separate sessions first.
- ○ **Packages for the suite** (Phil, 2026-12-01: when someone wants to install it), after release builds: Debian and Fedora packages (the AUR package and the Tauri app come first, in 0.14.0), and a container image for NAS users, each with its systemd unit or compose file; one for photoRx and glitchRx together. Linking libjpeg-turbo statically, as glitchRx plans for its macOS build, leaves a single file with nothing to install beside it. What already keeps this easy, and should stay so: one binary with the web app inside, data in one folder (`~/.local/share/photorx`, `--data`), settings by flag or environment, no network calls, and data folders from any older version opening in a newer one.
- ○ **A haptic tick** on each decision: iOS 18's switch trick, Android's vibration; a setting (Phil, 2026-12-01: later).
- ○ **Redo**, if undo turns out to need it.
- ○ **Copy and paste steps** from one photo to others (Lightroom's Copy
  Settings): an idea for later, not batch editing (Phil, 2026-12-04).
- ○ **Hardware keys as a theme** (style C in `~/.claude/patterns/keys.md`), a toggle in Settings; Phil will tweak the look first (2026-12-01).
- ○ More RAW formats (Nikon, Sony, DNG), full RAW decoding.
- ○ **Painting masks through the turn and tilts** (D-64): only if using
  masks on straightened photos asks for it.
- ○ **Correcting the capture date and adding a location** (film scans, a
  camera with a wrong clock): overrides what the camera wrote, so it
  changes sorting and stacks; a brief of its own.
- ○ Duplicates, multi-user, a command-line tool,
  reading existing XMP sidecars into the index.
