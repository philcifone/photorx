# Roadmap

Where photoRx is going. Each coming version gets a section saying what
goes in it, and that section is the plan it is built from. Once a version
ships it leaves this file: what changed is in `CHANGELOG.md`, `SPEC.md` is
updated to match, and the plan moves to `docs/archive/build-plans.md`
(phase 0 to 0.15.0 are there). Each feature still goes through
`~/.claude/feature-design.md` (brief, options round, slices) when its turn
comes.

Legend: ✓ done, ▶ in progress, ○ planned, ⏸ postponed (kept, no date).

## 0.18.0: solid ground, masks, and black and white

Phil, 2026-12-22: fewer, bigger releases. A release is several finished
pieces of work, each its own branch, merged to `main` when done and
tried there; the version goes out when Phil says. A bug that bites in the
meantime can still get a small fix release of its own. Three parts, in
this order:

1. [Engineering](#part-1-engineering)
2. [Masks, and duplicating a piece](#part-2-masks-and-duplicating-a-piece)
3. [Black and white](#part-3-black-and-white)

### Part 1: engineering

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

#### Surviving a panic (shared with glitchRx)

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

#### Logs (shared with glitchRx)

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

#### The release check (shared with glitchRx)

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

#### Fuzzing (shared with glitchRx)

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

#### Small fixes from glitchRx

● Built: the smush line coming loose, crop ratios
on whole pixels, the phone's crop screen, the crop key's LED, and Secure
cookies.

#### Migrations (photoRx's own)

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

#### Two windows on one server (a bug, found in ScanRx: fix first)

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

### Part 2: masks, and duplicating a piece

○ Phil, 2026-12-22. Shared with glitchRx throughout. The brief,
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

#### Where each part lives

- **Engine: `glitchrx-core`**, as now (`mask.rs`). New mask kinds and the
  duplicating step are built in glitchRx's repository, tagged, and pinned
  here.
- **Screen: `rx-ui`.** `MaskPainter`, `MaskToggle`, `lib/mask.ts` and
  `lib/shapes.ts` are identical in both apps (2026-12-22); `BlendSection`
  differs by a few lines. They read each app's store today, so moving them
  means state in as props and changes out as callbacks.

#### Order of work

1. **Here, with `rx-ui` linked:** the mask tools move to `rx-ui`, with the
   live brush, cursor and mask views (no engine or format change). Tag and
   push `rx-ui`; pin the tag here.
2. **glitchRx:** pin the same tag, delete its copies, wire the shared ones
   to its store. Then the engine work below, and a glitchRx tag. The new
   setlist version lands well before 1.0.0 makes the formats official.
3. **Here:** pin that `glitchrx-core`; the new parts' controls go in
   `rx-ui`, and both apps move their pins.

#### The brush and the overlay (screen only)

- ○ **A true live brush:** the stroke drawn with its hardness, the part's
  opacity and its feather, so nothing jumps on release. Erasing and a
  subtracting part take red away as they paint; Paint out is respected.
- ○ **The cursor** shows hardness: an inner ring where the brush is full,
  the outer one where it ends.
- ○ **Mask views:** the red overlay, black and white, or the cutout on
  gray; and a choice of overlay color, for red subjects.

#### New in the mask engine (a new setlist version)

These say *where* a step shows, so they are parts or settings of a mask,
not effects.

- ○ **Refine edge:** a rough mask follows the photo's own edges (hair, a
  skyline), with a guided filter; no machine learning. The biggest gain in
  quality.
- ○ **Color range:** tap a color, the mask follows it.
- ○ **Flow, and pen pressure:** paint built up stroke by stroke.
- ○ **Grow or shrink** a part's edge.
- ○ **Loop:** a freehand outline, kept as a pen path.
- ○ **Ellipse:** replaces Radial, which is only a circle.
- ○ **A list of masks** for the photo, which any step can use.
- ○ **Entering a mode leaves the one before it**, its work kept; shapes stay on
  the photo (screen only).

#### Duplicating a piece (its own step)

Phil, 2026-12-22: collage, not repair. The original stays where it is, and
a copy of the piece is placed: doubling a figure, glitching only the
piece, or everything but the piece. It changes pixels, so it is a step.

- **The step is called Collage.**
- ○ **How it works.** The step's mask is the *source*: outline the piece
  with any mask tool, leave mask mode, then drag, scale, turn or flip the copy. A feathered
  mask gives a soft-edged piece. It stays editable, and several copies are
  several steps (or a count, in the brief).
- ○ **Glitching only the piece, or all but it:** a mask part that means
  "the piece from that step" and follows it when it is dragged; Paint out
  gives everything else. The brief settles how a mask names a step so that
  reordering, grouping, smushing or deleting it is safe.
- ○ **What it needs:** an engine step that reads one place and writes
  another (a mask today only limits where a result lands); the cutout sent
  to the browser with its transparency, so dragging is smooth; zoomed
  patches rendered with the source area too.
- **Out of scope:** filling the hole behind a moved piece; pieces from
  another photo (Later, "Several photos in one window").

### Small fixes, before part 2 is built

On branch `small-fixes`: speed, step numbers, fewer words, the delete
animation. What is left:

- ○ **HSL's Lightness is too strong.** It pushes toward white: 30 lifts a dark
  tone more than two stops and washes color out. glitchRx first (below), then
  photoRx's pin moves.
- ○ **Zoomed in, a masked step is slow: first in part 2,** before the brush.
  The zoomed view renders only what is on screen where a step needs only the
  pixels near it, but a mask counts as needing the whole photo
  (`edit/part.rs`), so each change to a masked step renders all of it. On 26
  MP, per change: masked 1.0 to 1.2 s, Zone EQ 0.5, a step below Detail EQ
  0.3, a color step alone 0.004. Draw the mask for the part on screen;
  a feather or Refine adds a margin.
- ○ **A render nobody waits for any more should stop.** Tiles the page has
  given up on are rendered to the end, in the way of the next one. glitchRx
  stops them (`doc.is_current`, its `api.rs`): bring that here.

### The editor's top bar, a histogram, and the Raw toolbox

○ Phil, 2026-12-24, soon. One options round for the top bar and the
histogram, since they may share the room; a quick one for the Raw toolbox.

**The top bar on a phone.** The folder's name could not be read. The photo
count and the hold-for-original key are gone from it (the photo itself is
held).

- Phil's idea: the photoRx name tab comes back there, and opens more
  settings, sliding down as Artaraxia's phone menu does (its `.phone-menu`
  in `static/css/app.css` and `templates/base.html`: the tab is the drawer's
  handle and hangs from its foot).
- To settle: what the drawer holds, and where the way back to the photos
  goes, as the back arrow stands where the tab would.

**A histogram** in edit mode, that can be put away.

- Phil's ideas: in the top bar, or something small and subtle at the
  photo's edge, as the add tab is.
- Clipping warnings with it (beta feedback asked for both).
- The server counts one already, for Levels and Curves
  (`POST /api/photos/{id}/histogram`).

**The Raw toolbox** should match the steps: a card per kind of setting, each
folding open, on the phone as on the desktop.

- **Curves is a card of its own,** and its key leaves the header.
- **The gray-point picker goes in the White balance card.** As now, both are
  bare icons in the header.
- **Room by use:** Saturation gets a half-width slider and matters; Dehaze
  gets a whole row and is rarely used.
- **The header:** the Done key is too large and not centered.
- Proposed cards, in order: White balance (picker, Temperature, Tint), Light
  (Exposure, Highlights, Shadows, White point, Black point), Curves, Color
  (Vibrance, Saturation), Detail (Sharpen, Noise, Color noise), Highlights
  (Rebuild, Show clipped), Haze (Dehaze) last. The desktop has four such
  cards already (`RawTool.svelte`, `GROUPS`).

### Part 3: black and white

○ Phil, 2026-12-08 and 2026-12-22. A detailed black and white area, which
must work really well on **scanned black and white film** (scanRx's
`.snrx` positives and older scans), not only on color photos made gray.
Brief and options round first, tried on Phil's own scans.

- **A scan is already gray**, so Conversion does nothing for it. Tone and
  toning carry the film side, and get the most care.
- ○ **Tone by zone:** the Zone System (zones 0 to X) and paper grade (0 to
  5), in a darkroom's words. Reuse Zone EQ's engine and Curves where they
  fit rather than build a second one.
- ○ **Toning:** split toning for shadows and highlights, with darkroom
  presets (selenium, sepia, platinum, cyanotype) and a paper base tint.
- ○ **Conversion**, for color photos: a mixer (how bright each color
  becomes in gray) with presets: lens filters (red, orange, yellow, green,
  blue), film responses (panchromatic, orthochromatic, infrared-like;
  could follow Ilford's and Kodak's published spectral sensitivity
  curves), and a manual per-hue mode.
- Film grain exists already and sits with the group; real film has its
  own, so it is never added unasked. Check Sharpen and noise on scanned
  grain.

#### The tool list on a gray picture

○ Phil's idea: tools that cannot help a gray picture get out of the way,
so the list does not grow cluttered. Not a second view: the same list,
filtered.

- **Out of the way:** White balance, Vibrance, HSL, Color balance, Hue EQ,
  Neutrals EQ, Conversion. The black and white group comes first. Light,
  Detail EQ and Pixel stay.
- **Hidden behind "Show all", or dimmed:** options round. Proposed:
  hidden, since dimmed tools still clutter.
- **Never locked:** steps already in an edit always show and run; only
  adding is filtered.
- **How it knows:** measured from the pixels with some tolerance (a gray
  scan is often stored as RGB, sometimes with a slight cast); scanRx's
  film type could settle it for `.snrx`. A color photo with a Conversion
  step counts as gray after it. The user can override.

## 0.19.0: several photos, and getting them in

The second big release. Briefs and options rounds first; the longer notes
are under [Later](#later-in-no-set-order).

- ○ Several photos in one window, on 0.18.0's one app at a time; then
  copying steps and masks between photos, and placing a piece of one photo
  in another.
- ○ Import a shoot or a card.
- ○ Compare over a whole burst (below).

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
  - **In glitchRx 0.11.1**, to stand where photoRx 0.17.0 does:
    - Zoom: load around the view, from `rx-ui` v0.1.0's `tiles`
      (`docs/briefs/zoom-prefetch.md`; photoRx `ZoomStage`, `web/src/lib/zoom.ts`).
    - The upgrade of jams kept in the browser: glitchRx's `upgrade()`
      takes an unversioned jam as current, so one kept from before 0.11.0
      with `tones`, `range` or `channel` does not move into its tabs
      (photoRx `web/src/editor/lib/upgrade.ts` and its test; jams saved
      with their version).
  - ✓ `rx-ui`'s shared editing pieces: on glitchRx's branch `edit-mode`.
  - **HSL's Lightness, gentler:** `effects/hsl.rs`, `Change::apply` adds
    `(1 - l) * light`. Proposed: `l * (1 - l) * light`, the same going down,
    so black and white stay put and the midtones move most. HSL's version 4,
    with a setting for which of the two, `fill`ed with the old one so saved
    edits look the same. The strength is Phil's to judge on photos. Then a
    `glitchrx-core` tag for photoRx to pin.
  - **Step numbers after Unsmush:** `stepnames.ts` counts the smush's steps
    and repairs twins (photoRx `stepnames.ts`, and `numberSteps` in
    `app.svelte.ts`).
  - **The delete animation** (photoRx `slideaway.ts`), if wanted there.
  - **The picture staying put as it sharpens, to check there:** `Raster::resize`
    cuts at whole pixels, which moved photoRx's picture by up to a third of a
    pixel between the quick and the sharp render. glitchRx shrinks with the
    same function for both. photoRx's cure is `media::shrink_exact`; there it
    must not touch exports or work sizes, which are fixed to the byte.
  - **Zoomed in, only the part on screen** (photoRx `edit/part.rs`), for
    steps that need only nearby pixels.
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
  "Import a shoot or a card" (Later) to choose where the copies go.
- ○ **Hardware keys (LEDs) for settings, as scanRx's: Phil's call,
  setting by setting.** Nothing starts until he names one. (The keys
  themselves came with 0.17.1; the color labels' circles glow as the LEDs
  do.) For reference: `~/.claude/patterns/keys.md`, and scanRx's
  `NamingDialog.svelte`.

## Postponed

- ⏸ **Smart collections**: saved filters. Phil's name for the button: "Save
  this view", at the right end of the filter row. Parked by Phil,
  2026-12-01: exports cover it for now; core culling first.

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

- ○ **Copy edits to many photos** (see "Copy and paste steps" below).
- ○ **Wider color**: export in Display P3 or a wider space, profile
  embedded.
- ○ **Soft proofing** with a paper's profile (with the print work, postponed).
- ○ **LUTs** (`.cube` files) as a step.
- → **Vignette and grain, spot healing and lens corrections**: moved up
  to 0.13.0 (Phil, 2026-12-05).
- ● ~~A detail equalizer~~: built in 0.10.0 as Detail EQ.

## Later, in no set order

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
