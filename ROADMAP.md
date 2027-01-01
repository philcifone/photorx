# Roadmap

Where photoRx is going. Each coming version gets a section, the plan it is
built from. Once it ships it leaves this file: `CHANGELOG.md` says what
changed, `SPEC.md` is updated, and the plan moves to
`docs/archive/build-plans.md`. Each feature still goes through
`~/.claude/feature-design.md` (brief, options round, slices) when its turn
comes.

Legend: ✓ done, ▶ in progress, ○ planned, ⏸ postponed (kept, no date).

## 0.21.0: Layouts

Goal: a birth announcement, a greeting card or a page of several photos, made in a place
of its own. How it works and why: `docs/briefs/layouts.md`; how it looks:
`docs/options/layouts/`.

- ○ **Layouts:** a page of a fixed size, with photos from the whole library, words, shapes
  and a background. Kept in the database, exported to `layouts/` in the export folder.
- ○ **The tray:** photos collected across folders. A piece of its own, for collections later.
- ○ **One fill tool** for whatever has a color on a layout: Color, or Gradient with
  Direction, Length and Middle. Made from Shape's card, in `rx-ui`.
- ○ **One switch key:** the lit on/off key of steps, groups and the canvas, written out
  three times here and in `rx-ui`, and once more in glitchRx's step card. One piece in
  `rx-ui`, looking as now.

**Dropped:** gradient text in an edit (a gradient Shape step with a Letters mask does it),
flipped masks, flips and turned text in an edit.

**glitchRx is needed for nothing**, so there is no setlist version 19 and no glitchRx release.
It can take the switch key and the fill tool from `rx-ui` when it next moves its pin.
One session changes `rx-ui` at a time.

## The design system: one of each, in all three apps

Right after 0.21.0 (Phil, 2026-12-31: as soon as possible). No new features. A **design
system** is the approved parts, how they are arranged and when each is used; its code is the
component library, `rx-ui`. Behind it is **refactoring**: changing how code is built, not
what it does. What that pays off is technical debt, a second version of something made
because it was quicker that day; the rule against it is DRY, "don't repeat yourself".

- ○ **1. The inventory:** every button, card, window and heading, list, picker, bar and page
  arrangement in photoRx, glitchRx and scanRx, pictured side by side. The copies `just shared`
  names, Export's sizes (in Edit, on a layout, in Canvas), the messages and how things
  open (Postponed, below) are part of it. Already liked by Phil: the message card that
  slides up at the foot (`SavedNotice`), as on a glitchRx project's Edit key.
- ○ **2. Phil picks,** kind by kind, as an options round: the one to keep, or several with
  when each is used, and where a tool may differ. Two that only look alike stay two.
- ○ **3. The gallery** (started before 0.21.0 goes out, with photoRx's pieces): a page in `rx-ui` that shows every approved piece, live, light and
  dark, phone and desktop, with its name and when to use it.
- ○ **4. The rules:** one short file beside the gallery for page arrangements and standards
  (such as Edit and X at the top right). `~/.claude/design.md` points to it, and a new
  feature starts from it: use the approved piece; where several fit, Phil chooses; where
  none does, propose one for the gallery.
- ○ **5. The apps move over,** one at a time: photoRx, glitchRx, then scanRx's refresh. It
  pins `rx-ui` 0.2.3, with older keys and the card that slides up. Phil lists first what
  scanRx keeps; what is better there goes into `rx-ui` for the others.

## 1.0.0: the file formats made official

The goal everything before it works toward: `.phrx`, with glitchRx's
`.glrx` and scanRx's `.snrx`, published as official formats. The plan is
in glitchRx's `docs/roadmap.md`, 1.0.0.

## Left from shipped releases

Open items that came up during a release and did not ship with it; the
release's full plan is in `docs/archive/build-plans.md`.

- ○ **AVIF for a layout's export** (from 0.21.0): it can be clear, as PNG and TIFF are.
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
  - **An icon in the middle of its key** (`.icon-btn` in `app.css`): into `rx-ui`'s
    `depth.css` at its next tag, as every app's icons lie 1.5 px off, then out of here.
  - **Its raw test files from photoRx's `fixtures-1` release** (the `fixtures` recipe
    here), not raw.pixls.us, which held up photoRx 0.19.2 by being down.
  - **Mounted drives (NAS, USB) in the folder picker by themselves** (Phil, 2026-12-29),
    once settled and built here. It has the `browse` list and Settings' part already.
  - **The file picker loads the thumbnails in view first** (Phil, 2026-12-30): far down a
    big folder it waits for all those scrolled past. photoRx's fix is `ced29fa`:
    `web/src/lib/thumbqueue.ts`, and on the server a render keeps its place when its
    request is dropped. Its `OpenDialog.svelte` has the browser's `loading="lazy"`.
  - **The working line finishes its pass** (Phil, 2026-12-30), as the Steps heading's line
    does, in place of fading wherever it is: `web/src/components/WorkingLine.svelte`. With it,
    if wanted, the gap through the Steps line in time with it (`StepStack.svelte`).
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

- ⏸ **The app's messages, one template for each of six kinds** (today 28 looks).
  Overview and options: `docs/options/messages/`. Parked by Phil, 2026-12-30, for another
  look. His answers so far:
  - Passing news: A, the floating card. It must not cover the bottom bar or its keys.
  - Please wait: B, the line and then the floating card; not sure. The pill could cover the
    photo. The desktop app's start screen is not part of this.
  - The other four: not answered.
  - To fix with it: "Not saved" explains itself only in a tooltip; Settings puts its error at
    the top, out of sight once scrolled; a failed undo or save goes away after 12 seconds;
    the sign-in page says nothing when the token is wrong.

- ⏸ **One way for things to open** (Phil, 2026-12-30: "3 different things going on"; not
  now). With the messages above, the start of a style guide for the family. Needs an
  options round. Today, from the same row of keys:
  - Masks and the Raw toolbox take the steps' place in the panel; Crop is a screen over the
    photo, with no heading (`rx-ui`'s, so glitchRx's too); Layouts is a page over everything,
    of its own making; the rest (Export, Keywords, Import) are cards, a `<dialog>`, some of
    which rise from the foot (`dialog.rises`).
  - Phil wants Crop closer to Layouts: the same X, and a heading in Young Serif at least.
  - Opening one should put the others away. Raw and Crop do; Masks stays open under Layouts
    and is there again after.
  - Proposed: a tool in the panel, a screen for work on the photo, a card for a choice, all
    with one heading (mark, name, X); one place in the code that knows what is open. Layouts'
    page would be a card: a `<dialog>` is over everything and keeps keys to itself, which that
    page had to be taught (the tabs cut off, Escape closing two things).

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
  saved filters (Postponed). A collection is the strip (0.21.0) kept under a name: Add to
  collection is one more line in the green tab's drawer, and opening one puts its photos
  back on the strip. Keeping photos past a reload is this, saved by hand: the strip itself
  starts empty.
- ○ **Cutouts with the mask tools** (Phil, 2026-12-31: with the tools there are, not new
  ones). Today a layout cuts a photo out by a drawn line. In Edit, masks already select by
  brush, color, brightness, shapes and letters. Missing is the link: a mask chosen in the
  photo's edit as its cutout, which a layout then draws clear outside it, soft edge kept. The
  layout draws photos without transparency today, so that comes first.
- ○ **A layout saved as a `.phrx`** (Phil, 2026-12-31: maybe, later). The layout lives in the
  library, and Forget and merges keep it; this is for another computer or an archive.
  - **Proposed: the same file type, not a new one.** A `.phrx` is a zip with a manifest; its
    kind says photo or layout. One type to open, back up and make official (1.0.0).
  - Always inside: the page, each photo's edit, each photo's path, size and fingerprint, and
    a small picture of the page. In the library it was made in, the photos are found by those.
  - **Photos inside**, a switch: the originals too, for another computer. Large.
  - **Without them**: a finished picture of the page as well, a lossless PNG or a JPEG. It
    can be seen and printed anywhere, and edited only where the photos are.
  - On the strip it goes into Export's PDF as layouts do now: one more kind of page (`Of` in
    `api/book.rs`, `PageOf` in the page).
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
- ○ **More RAW formats**, an ongoing thing. photoRx opens RAF, CR2 and DNG. The decoder it is
  built on (rawler) reads many more, and is told about each camera by a small file of its own
  (`vendor/rawler/data/cameras/`), so mostly it is photoRx that has to be told.
  - **First, a seam: one profile for each format**, as scanRx's `profile.rs` is for a scanner.
    It says the format's endings, how its stored picture and its facts are read, and its name
    inside a `.phrx`. Today that is spread over `scan.rs`, `media.rs`, `meta.rs`,
    `keywords.rs`, `glrx.rs`, `edit/phrx.rs` and the page's lists. Then a format is one
    profile, one test file and its golden hash, which a contributor can add. A camera missing
    from a format that works is a camera file, sent to rawler too.
  - **Then CR3** (Canon mirrorless) **and NEF** (Nikon, mirrorless too), then ARW (Sony).
    Nikon's High Efficiency NEFs (Z 8, Z 9, Z 6III and later) do not decode in rawler 0.8.0:
    those would show the camera's own picture, and say why they cannot be developed.
  - **After those, as asked for:** ORF (Olympus, OM), RW2 (Panasonic), PEF (Pentax), SRW
    (Samsung), and others rawler has a decoder for.
  - **Needs a real file of each**, that may be public (CC0): raw.pixls.us has them by camera,
    or a friend's own photo. A compressed and an uncompressed one where the camera has both.
    They go in a new `fixtures-2` release. None of the formats above has been tried yet.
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
