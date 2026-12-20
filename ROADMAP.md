# Roadmap

Where photoRx is going. Each coming version gets a section saying what
goes in it, and that section is the plan it is built from. Once a version
ships it leaves this file: what changed is in `CHANGELOG.md`, `SPEC.md` is
updated to match, and the plan moves to `docs/archive/build-plans.md`
(phase 0 to 0.15.0 are there). Each feature still goes through
`~/.claude/feature-design.md` (brief, options round, slices) when its turn
comes.

Legend: ✓ done, ▶ in progress, ○ planned, ⏸ postponed (kept, no date).

## 0.17.0: opening `.snrx`, tabs that keep their settings, quarter turns, and surviving bad files, logs, a release check and fuzzing

One release (Phil, 2026-12-19): opening scanRx's `.snrx`, the tweaks
and the tool changes below, and the engineering work. In the engineering
work nothing in the app looks or works differently and every render and
export stays byte for byte the same. The engineering work comes from the
senior-engineer review (Phil, 2026-12-15), the same review glitchRx had
for its 0.10.2. Most of it is shared with glitchRx 0.10.2: **whichever
app builds a piece first is the original the other copies**, and both
CHANGELOGs say so.

**Order** (Phil, 2026-12-19): ● `.snrx`; ▶ quarter turns (merge after
Phil's check); then (1) ● the PWA blur test page and the icon background,
together; (2) ▶ the small items, matching glitchRx where it has them, with the
bottom bar made the same in both and the add tab on the desktop (Phil,
2026-12-19); (3) ● the tabs brief and options round here, then ▶ the
handoff to glitchRx (it builds the tabs, the shared core first, and
copies the rest under "To bring to glitchRx"), in one trip; (4) the
engineering work last, possibly built in glitchRx first and copied here.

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

### Opening `.snrx` (photoRx's own, from scanRx) ●

Brief: `docs/briefs/snrx-open.md`; behavior: SPEC 15.5. Built on
`snrx-open`, merged: a `.snrx` is a photo kind shown by its preview, with an SNRX
label, never stacked; Edit opens its 16-bit positive; the info panel
shows its scan and conversion; a project from one carries the positive.
The `phrx` fuzz target below takes this reader too.

### Tabs that keep their own settings (glitchRx builds it first)

Brief: `docs/briefs/tabs-own-settings.md`. Options round decided
(Phil, 2026-12-19: 1A 2A 3A 4B, the recommendations):
`docs/options/2026-12-19-tabs.html`. Handed to glitchRx; photoRx takes
its tag.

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

### Quarter turns, in Crop and in culling (photoRx's own) ▶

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

glitchRx has no quarter turn; offered under "To bring to glitchRx".

### The PWA's blurred top bar on iPhone (shared: the family) ●

Found with a test page on Phil's iPhone (2026-12-19): a top bar that is
part of the layout draws blurred on start in home-screen mode, and a
`position: fixed` one does not; nothing else tried helped, and a dialog
cleared it only for a while. Built on `fixed-top-bar`: the bar is fixed
and the shell keeps its row, empty, so nothing moves (pixel-identical at
390 and 1440 px). The family note is `~/.claude/patterns/pwa.md`;
glitchRx and scanRx take the same change.

### The home-screen icon's background (photoRx's own) ●

Every photoRx build is on #1d2021 (checked 2026-12-19: both SVGs, the
manifest, the served PNGs, the Linux PNGs, the Mac icon's tile), as are
glitchRx's. Re-adding glitchRx to the home screen changed nothing, and
Phil let it go. libaraxia's files are #282828 (`~/.claude/patterns/app-icon.md`).

### Small items (Phil, from regular use; photoRx's own unless noted)

- ● **The Toolbox heading** (on `quarter-turns`): always green, with the
  changed-tab dot when it holds a mask or opacity, and "· masks &
  opacity" after it, saying what it holds. To glitchRx too (below).
- ▶ The rest are on `small-items` (from `fixed-top-bar`), green, for
  Phil to check:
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
- ▶ **The add tab on the desktop** (on `desktop-add-tab`, from
  `small-items`; Phil, 2026-12-19): the phone's add tab on the steps
  panel's right edge in place of the tool rail, which is cut. A mouse
  resting on the edge brings it out (hover intent, 120 ms) and it goes
  back 1.2 s after the mouse leaves; the plus and the groups are clicked.
  The tools row stays over the panel; the screen dims as on a phone. No
  options round: it is the phone's layout. glitchRx copies it (below).

### Surviving a panic (photoRx's own)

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

### Logs (shared: glitchRx 0.10.2's "Logs")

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

### The release check (shared: glitchRx 0.10.2's "The release check")

- **`just package-check`:** builds and tests the way the package does,
  from a clean `git archive` of `HEAD` with no raw fixtures, `npm ci` and
  the web build, then the PKGBUILD's own test command (`cargo test
  --frozen --release -p photorx -p rx-develop -p rx-raw`). It catches a
  test needing a file that is not in git, and a `Cargo.lock` that does
  not match (`--frozen`). Run by hand at the review: it passes today
  (STATUS has the result); this keeps it so.
- Run in CI on every push to `main` (a job of its own, after the gate),
  and as a step in the release runbook before tagging.

### Fuzzing (shared: glitchRx 0.10.2's "Fuzzing")

- **`cargo-fuzz`** (libFuzzer) targets in `fuzz/`, outside the workspace
  and the gate (it needs the nightly compiler, for fuzzing only):
  - `raw`: rx-raw's `probe`, `preview` and `develop` on any bytes
    (rawler underneath). rx-raw is photoRx's crate, so this target is the
    original glitchRx takes.
  - `decode`: `media::decode_reader` on any bytes (PNG, TIFF, WebP,
    AVIF, BMP) and the JPEG path through turbojpeg.
  - `previews`: the RAF and CR2 preview readers, the PSD reader, and the
    EXIF and dimension reads of the header pass. They read from a path
    today; they take any `Read + Seek` instead, as glitchRx's `peek.rs`
    will (the two are near copies; one way of doing it for both).
  - `xmp`: the keyword reader (`keywords.rs`, embedded XMP and
    sidecars) on any text, and the export's XMP embedding into JPEG, PNG
    and TIFF bytes it did not write.
  - `phrx`: `glrx.rs`'s readers (the zip, its manifest, the original and
    preview entries) on any bytes, from a `Read + Seek` likewise.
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
  caught and reported upstream; photoRx's side is that it cannot take
  the server down (above).

### Migrations (photoRx's own)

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
  - From 0.16.1's review: if glitchRx has background threads with a
    "running" flag or a lock a panic could poison, the same guards
    (0.16.1, "Surviving a panic"). glitchRx's 0.10.2 has no such item.
  - Offered in earlier handoffs, not yet in glitchRx's CHANGELOG (check
    there first): the soft-patch fix (its `cropKey` has photoRx 08b6e86's
    bug), the Lighting step (rx-develop `tone.rs`), and rendering zoom
    patches by region (photoRx `edit/part.rs`).
  - From 0.17.0 (Phil, 2026-12-19: keep everything glitchRx needs here):
    - The Toolbox heading: always green, the changed dot when in use,
      and a subtitle of what it holds. glitchRx's is longer
      ("encoding, channels, bands, opacity, masks"), so there the
      heading wraps on a phone rather than cutting it off.
    - The PWA's blurred top bar: the bar `position: fixed; top: 0;
      left: 0; right: 0`, its grid row kept, empty (photoRx
      `TopBar.svelte`; `~/.claude/patterns/pwa.md`). scanRx too.
    - Tabs that keep their own settings: glitchRx builds it first
      (0.17.0's section; the brief and the decided options page).
    - Zoom: load around the view, once photoRx has built it (above).
    - The version in `systemctl status` (its 0.10.2 has the same item):
      photoRx's `notify.rs`, `Type=notify` in the unit, `notify::ready`
      once listening.
    - The film strip's handle has no counterpart (glitchRx edits one
      photo); the working line was glitchRx's.
    - The bottom bar, the same in both (Phil, 2026-12-19): glitchRx's
      order, which photoRx now follows (name, size and "at WxH", then
      on wide screens the file facts and a raw's settings, then the
      render time with exact or approximate), and photoRx's version tag
      at the right end (`margin-left: auto`), dim, always, phones too:
      not only when no photo is open. photoRx's Saved or Saving sits
      before the tag; glitchRx's "too heavy live" where its render time
      is. photoRx `Editor.svelte`, its `footer.status`.
    - The add tab on a desktop, in place of the rail (Phil, 2026-12-19,
      undoing glitchRx's D-87 in both): `EdgeTab` shown at every width
      on the jam panel's right edge, its tools row stopping at the
      panel's left edge (`--left`); a mouse resting 120 ms on the edge
      brings it out and it goes back 1.2 s after leaving (hover intent,
      `hoverIn`/`hoverOut`); the cards' room for it at every width; the
      rail, its grid column, `lib/rail.ts` and the Escape check for its
      menu cut; the group's `about` as its button's tooltip. photoRx
      commit fa8c9dc.
    - Quarter turns (Phil, 2026-12-19: build them): `lib/turn.ts`, the
      `turn` marker in the frame, and `CropTool`'s `spin` hook, which
      draws the last picture turned while the turned one comes.

## Alongside, any time: in step with glitchRx

Phil, 2026-12-05: the two apps grow parallel rather than opening each
other's files (D-65).

- ○ **The shared crates and UI package** (D-9): the server shell, token
  auth, design tokens and the UI kit first; then the editor and masks,
  copied today from glitchRx (D-50, D-64), so a fix lands in both.
  Decided (Phil, 2026-12-19): three repos stay; Rust shares by crates
  pinned to tags, as now; the web side gets one shared package, `rx-ui`,
  pinned to tags the same way, filled a piece at a time, starting with
  the next feature both apps need (zoom prefetch). Pieces copied today
  move only when one changes in both.
  - Candidates, from the "copied from glitchRx" notes in photoRx's code
    (not yet compared line by line: diff each against glitchRx's before
    moving it; ticked once it lives in `rx-ui` or the shared crates):
    - [ ] The design tokens (`app.css`) and the editor's control styles
      (`editor.css`).
    - [ ] The top bar (`~/.claude/patterns/top-bar.md`), now fixed in both.
    - [ ] The working line and its `work` signal.
    - [ ] The bottom bar's layout (now the same in both).
    - [ ] The add tab (`EdgeTab`, `lib/edgetab.ts`), once glitchRx has
      the desktop version.
    - [ ] The controls: sliders with number boxes, the curve editor
      (`CurveField`), levels, the color dots (`SetField`).
    - [ ] The step cards and list editing (`StepStack`): drifted (steps
      and jams, photoRx's Raw and Canvas cards); likely last.
    - [ ] Zoom and pan (`lib/view.ts`, the zoomed patch); the tiled
      prefetch is built there from the start.
    - [ ] Small helpers: `lib/storage`, `lib/hold` (tips), `lib/latest`
      (latest-wins queue), `lib/history` (undo), the tool groups
      (`lib/palette`) and icons.
    - [ ] The mask painter and the crop tool (photoRx's crop has grown
      geometry, so its hooks first).
    - [ ] Rust, not `rx-ui`: the server shell, token auth and embedded
      assets, as a shared crate.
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
- ● **Opening `.snrx`**: in 0.17.0 (above).
- ○ **Its folder picker** (glitchRx's, which scanRx reuses), for
  "Import a shoot or a card" (Later) to choose where the copies go.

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
