# Roadmap

Where photoRx is going. Each coming version gets a section, the plan it is
built from. Once it ships it leaves this file: `CHANGELOG.md` says what
changed, `SPEC.md` is updated, and the plan moves to
`docs/archive/build-plans.md`. Each feature still goes through
`~/.claude/feature-design.md` (brief, options round, slices) when its turn
comes.

Legend: ✓ done, ▶ in progress, ○ planned, ⏸ postponed (kept, no date).

## 0.21.0: gradients and flips, from the tools already there

Phil, 2026-12-28. One tool for each, used everywhere it fits.

**The goal they work toward:** a nice postcard to send out, a birth announcement or
a greeting card, made from a photo. There is no card maker: each tool does one job,
is useful by itself, and a card is what they make together.

**First, a brainstorm with Phil**, before the brief: make one real card (a birth
announcement) with the tools as they are, and note where it gets hard. What comes out
of it is added here or put off; no idea in this list is decided.

- There already: the canvas (size in inches or cm, dpi, a border for each side, a
  background color), text in 22 fonts, shapes with fills, gradients and borders, layers
  in the photo or over the canvas, and Export's print size.
- **Layouts** (Phil, 2026-12-29), photoRx only: a place of its own, opened from the grid, to
  lay out several finished photos with text, shapes and borders. Not an editor, and the
  only place that takes more than one photo; an edit's canvas keeps its one. No tabs. Phil's
  sketch: a blank file in a "layouts" folder in the export folder (made at first use, or
  set in Settings), and a key to add photos, perhaps on the accent tab.
  - Proposed: each photo is rendered once, with its edit, and only that picture is
    placed. No steps run in a layout, so five photos are five pictures to move.
  - Proposed: what is saved is a layout that can be opened again (which photos, where, the
    text and shapes); PNG, JPEG or the like is its export. A picture as the working file
    could not be changed afterward.
  - The engine needs nothing new for it: `glitchrx-core`'s `Drawn::draw` and
    `Lettering::draw` already draw on any pixels. The photos are placed by photoRx.
  - To decide: where a layout is saved and in what format (hard to undo); what happens when
    a photo in it is edited again, moved or gone; where it opens from; crop within a frame.
- To talk about: lining things up (centers, edges, even gaps); a card's layout used again with
  another photo; the common card sizes; room for a printer's trim (bleed); a back or an
  inside; a PDF for a print shop.
- For each: is it a tool that helps outside cards too? If not, leave it out.

**Planned already** (what glitchRx is needed for: below):

- ○ **A gradient wherever there is a color:** text and the canvas's background, as
  shapes have it now. On screen, the fill part of `rx-ui`'s `ShapeCard` (none, color,
  gradient, its far color and its turn) becomes a piece the three share.
- ○ **Flip, left to right and top to bottom:** text, shapes, a gradient's direction, and
  masks. A mask's drawn parts are mirrored where they lie; parts that read the photo
  (color, brightness) have nothing to flip. Collage flips left to right only, and gets
  top to bottom from that and half a turn. Text cannot do the same: it has no angle in
  the setlist, so it needs a flip each way, or to be turned (useful on a card too).
- ○ **The app's messages, all alike** (Phil, 2026-12-29). First an overview page of every
  one there is, each as it looks now, sorted by kind: passing news (`BottomCard`, "Opening
  NAME", the saved-file notice), a notice that waits for OK (`LibraryNotice`), a question,
  a form refused (the red lines in Settings, Export, Import, Exclude, Keywords, Add and
  Remove a library). Then Phil picks a style for each kind, and each becomes one template
  that every message of its kind uses.
- ○ **One switch key:** the lit on/off key of steps, groups and the canvas is written
  out three times here and in `rx-ui`, and once more in glitchRx's step card. One piece
  in `rx-ui`, looking as now; 0.20.1 fixed a style that had leaked into all of them.
- **To settle with Phil:** how a flip is saved, and whether text can be turned; a mask
  flips about its own middle or the photo's; where the two keys go; whether a gradient on
  text runs over the words or over their box.

**The order:** the brainstorm, the brief, the options rounds, Phil's picks, then the
build. Until he has picked, only the one switch key may be built.

**What glitchRx is needed for.** As little as possible: nothing goes into it or its engine
unless photoRx cannot do without. If the brainstorm drops all three rows, 0.21.0 needs no
glitchRx release.

| Piece | Why the engine | State |
|---|---|---|
| A gradient on text | it draws the letters' color | waits for the brainstorm |
| A gradient on an edit's canvas background | the setlist holds the canvas (a layout's own background is photoRx's) | waits for the brainstorm |
| Flips, and turned text, in an edit | the setlist holds text, shapes and masks | waits for the brainstorm |

A setlist change means setlist version 19, only for a setlist that uses it, and old ones
rendering byte for byte as before; then a glitchRx release, which photoRx pins. The controls
for these, and the switch key, go in `rx-ui`: one session changes it at a time.

## 1.0.0: the file formats made official

The goal everything before it works toward: `.phrx`, with glitchRx's
`.glrx` and scanRx's `.snrx`, published as official formats. The plan is
in glitchRx's `docs/roadmap.md`, 1.0.0.

## Left from shipped releases

Open items that came up during a release and did not ship with it; the
release's full plan is in `docs/archive/build-plans.md`.

- ○ **More crop ratios** (from 0.19.0), for film: 3:2 (35mm, 6x9), 4:3 (6x4.5, 6x8), 7:6
  (6x7), 2:1 (6x12), 17:6 (6x17) and 65:24 (XPan). Crop has 1:1, 5:4 and 16:9; Canvas
  has 4:3, 3:2 and 7:5 too.
- ○ **Looks** (from 0.19.0): quick toggles (faded, warmer, grain), and renaming a look
  in place.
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
- ○ **To bring to glitchRx** (photoRx says when to switch). Core tools only, and only
  what Phil asks for: the two apps are not meant to match. Its Source card and the
  groups of its add tab stay its own. What glitchRx 0.13.0 does not have yet:
  - **Zoomed in, only the part on screen** (photoRx `edit/part.rs`), masks, groups and
    Collage included, and the parts kept between changes (`edit/parts.rs`): in
    glitchRx's own 0.14.0.
  - **Shared styles into `rx-ui`**: the dropdown rule, the colors, fonts and
    base styles, then the add tab's `edgetab.ts` and the top bar, when each next changes.
  - **Its raw test files from photoRx's `fixtures-1` release** (the `fixtures` recipe
    here), not raw.pixls.us, which held up photoRx 0.19.2 by being down.
  - **Mounted drives (NAS, USB) in the folder picker by themselves** (Phil, 2026-12-29),
    once settled and built here. It has the `browse` list and Settings' part already.
  - On hold: the note on masks, once Phil has used them (Phil, 2026-12-05: "leave it for
    now").

## Alongside, any time: in step with glitchRx

Phil, 2026-12-05: the two apps grow parallel rather than opening each
other's files (D-65).

- ○ **The shared crates and UI package** (D-9): the server shell, token
  auth, design tokens and the UI kit first; then the editor,
  copied today from glitchRx (D-50, D-64), so a fix lands in both.
  How: CLAUDE.md, "The family". What could move to `rx-ui`: the web's
  `RX-UI:` comments (`just shared` in `~/coding/scanrx`). Rust, not
  `rx-ui`: the server shell, token auth and embedded assets, as a shared
  crate.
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
- ○ **Hardware keys (LEDs) for settings, as scanRx's: Phil's call,
  setting by setting.** Nothing starts until he names one. (The keys
  themselves came with 0.17.1; the color labels' circles glow as the LEDs
  do.) For reference: `~/.claude/patterns/keys.md`, and scanRx's
  `NamingDialog.svelte`.

## Postponed

- ⏸ **HSL ranges** (from 0.19.0). Hue EQ does the job without the artifact. The idea: tapping a color dot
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

- ○ **Copy edits to many photos**: copy and paste steps from one photo to
  others (Lightroom's Copy Settings), an idea for later, not batch editing (Phil, 2026-12-04).
- ○ **Wider color**: export in Display P3 or a wider space, profile
  embedded.
- ○ **Soft proofing** with a paper's profile (with the print work, postponed).
- ○ **LUTs** (`.cube` files) as a step.

## Later, in no set order

- ○ **Collections**: photos picked by hand from any folder of the library, kept under a
  name in the database; the files stay where they are. Not Smart collections, which are
  saved filters (Postponed). Built on the tray that Layouts brings (0.21.0): the tray is
  made as a piece of its own, so a collection can fill it and other tools can use it.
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
  big feature, kept in parity with glitchRx). Starts with a tab for a second
  image in the one window (a second double-clicked file already reaches the
  running app). A glitchRx effect already brainstormed needs a second image.
  Then, built on it: copy a mask from one photo to another, copy a step (a jam) from
  one to another, and placing a piece from one photo in another (within one
  photo: 0.18.0).
  Note only; a brief of its own when it comes.
- ○ **A beta server** for friends and testers, in its own container with nothing personal, for photoRx and glitchRx alike (Phil, 2026-12-01). Needs separate sessions first.
- ○ **Packages for the suite** (Phil, 2026-12-01: when someone wants to install it): Debian and Fedora packages, and a container image for NAS users, each with its systemd unit or compose file; one for photoRx and glitchRx together. Linking libjpeg-turbo statically, as glitchRx plans for its macOS build, leaves a single file with nothing to install beside it. What already keeps this easy, and should stay so: one binary with the web app inside, data in one folder (`~/.local/share/photorx`, `--data`), settings by flag or environment, no network calls, and data folders from any older version opening in a newer one.
- ○ **A haptic tick** on each decision: iOS 18's switch trick, Android's vibration; a setting (Phil, 2026-12-01: later).
- ○ **Redo**, if undo turns out to need it.
- ○ **Hardware keys as a theme** (style C in `~/.claude/patterns/keys.md`), a toggle in Settings; Phil will tweak the look first (2026-12-01).
- ○ More RAW formats (Nikon, Sony).
- ○ **Painting masks through the turn and tilts** (D-64): only if using
  masks on straightened photos asks for it.
- ○ **Correcting the capture date and adding a location** (film scans, a
  camera with a wrong clock): overrides what the camera wrote, so it
  changes sorting and stacks; a brief of its own.
- ○ **A copy of the marks and edits somewhere safe:** the marks file (0.20.0's
  Forget writes one), saved by itself each day to a folder of the user's choosing,
  such as a NAS. Daily backups already hold every edit, but on the same disk.
  Instead of a sidecar per photo: those would go in the library, or sit beside the
  database they are meant to outlive. To settle: on by default or not, how many
  are kept.
- ○ Duplicates, multi-user, a command-line tool,
  reading the rest of existing XMP sidecars (stars, title, caption) into the
  index; their keywords are read since 0.9.0.
