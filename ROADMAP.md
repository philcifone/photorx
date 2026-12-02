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
  - ○ The real app icon (Phil's call; a placeholder until then).
- ✓ **Big libraries** (2026-12-01): scans that never block, rescans of
  changed folders only, the tree a level at a time, excluded folders,
  View all pictures in this folder. Released as **0.2.0**, running on
  prod.

## Phase 2: usable for real

| # | Item | Notes |
|---|---|---|
| 2.1 | ◐ **Deployment** to the glitchRx LXC, as glitchRx's (Phil, 2026-12-01: personal prod; not deferred after all) | Done: `--root` (D-35), exports inside the library left out of the scan (D-36), README, `docs/hosting.md`, CHANGELOG and glitchRx's release practice, release 0.1.0. Left: Phil runs the steps in `docs/hosting.md` section 2. Choosing the library in the app moved to 2.12. |
| 2.12 | ◐ **Choose the library in the app**, as glitchRx does: Settings, saved in `config.toml`; `--root` pins it | D-41, option A. Done on branch `choose-library`: a database per library, settings in `config.toml`, switching by restart in place, deleting a library (D-42). Waits for Phil to try it; then 0.3.0. |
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
| 2.14 | ○ **The family top bar at 44 px**, as glitchRx 0.4.2 (its Unreleased, 2026-12-01): the name tab and green tab reach 4 px below it | glitchRx is the original (D-9); copy its change, note it in both CHANGELOGs |

## Phase 3: formats and viewing

| # | Item | Notes |
|---|---|---|
| 3.1 | ○ **`.glrx` files** in the library: grid and loupe show the edited preview, labeled GLRX | D-26. Not started: the scan skips `.glrx` today; what shows from glitchRx are its exports (JPEG, PNG, TIFF), ordinary photos. Editing waits for edit mode (phase 5) |
| 3.2 | ○ **Stacks**: one cell per shot, a setting, expandable; the format badge in the loupe opens the stack's files side by side | D-22; brings in a first, small part of compare |
| 3.3 | ○ **Zoom on demand**: Z and pinch (double tap is pick, D-33) | The full-size JPEG inside the file, read only when zooming (RAF 4416 px, CR2 full size) |
| 3.4 | ○ **Burst grouping**: shots taken moments apart grouped into one cell, like a stack, opened to cull them | Phil, 2026-12-01 ("sounds awesome"). Builds on 3.2; the gap that makes a burst needs an options round |
| 3.5 | ○ **Compare**: two to four photos side by side, culled in place; the way to choose within a burst | Un-parked by Phil, 2026-12-01. Builds on 3.2's side-by-side view |
| 3.6 | ○ **Grid size**: larger or smaller thumbnails; pinch on a phone, a control on a desktop | Phil, 2026-12-01. Remembered per device |
| 3.7 | ○ **Position line**: a thin line across the top showing where the current photo sits between the first and last of those shown | Phil, 2026-12-01: subtle, a simple line; position only, not picks or progress through decisions. In the loupe the open photo; in the grid the highlighted one, else the scroll position |

## Phase 4: organizing

- ○ **Batch culling**: select several photos (Shift/Ctrl-click, drag) and
  apply a decision to all.
- ○ **Rejects in the filter**, beside All, Picks and Unflagged, to review
  what was rejected (Phil, 2026-12-01).
- ○ **Sort order**: oldest or newest first, or by name (Phil, 2026-12-01).
- ○ **Filter bar and search**: flags, stars, colors, file type, camera, date,
  file name.
- ◐ **All photos**: one grid of the whole library. The view exists as "All photos below" a folder (D-39, 0.2.0); left: a way to it from the library itself.
- ○ **Keywords** (nested: `places/philly`), title, caption, notes.

## Phase 5: edit mode, the start (D-40)

Between organizing and the rest (Phil, 2026-12-01): set photoRx up for
edit mode. Brief, options round and slice plan first; built in its own
modules, hidden behind a setting until it is ready.

- ○ **The mode switch**: cull and edit, on a phone and a desktop.
- ○ **glitchRx's classic adjustments** (its Adjust group: levels, curves,
  HSL, color balance, invert), non-destructive (D-2, D-27), likely as the
  first crate shared with glitchRx (D-9), so a recipe renders the same in
  both.
- ○ **Export the edited photo** as seamlessly as glitchRx saves one: the
  share sheet or save viewer on a phone, the export folder, a download.
  The library is never written (section 2 of the spec).

## Phase 6: glitchRx and `.phrx`

- ○ **Open in glitchRx**: a photo or a `.glrx`, in one step (SPEC 10; needs a
  small glitchRx change).
- ○ **`.phrx` files**: photoRx's saved edit, glitchRx's recipe format
  inside (D-27, D-40). Brief first: contents, where it is saved, whether
  glitchRx opens it.
- ○ **The rest of the shared crates and UI package** with glitchRx (D-9).

## Phase 7: export lists

- ○ **XMP sidecars** into the data folder (SPEC 9).
- ○ **CSV and JSON lists** of the current filter.

## Postponed

- ⏸ **Smart collections**: saved filters. Phil's name for the button: "Save
  this view", at the right end of the filter row. Parked by Phil,
  2026-12-01: exports cover it for now; core culling first.

- ⏸ **A histogram** in the photo view: not for culling (Phil, 2026-12-01);
  perhaps in edit mode.

## Later, in no set order

- ○ **A beta server** for friends and testers, in its own container with nothing personal, for photoRx and glitchRx alike (Phil, 2026-12-01). Needs separate sessions or a view-only mode first.
- ○ **Release builds** made by GitHub Actions, so a server downloads a release instead of building; for both apps.
- ○ **Packages for the suite** (Phil, 2026-12-01: when someone wants to install it), after release builds: an Arch (AUR) package, Debian and Fedora packages, and a container image for NAS users, each with its systemd unit or compose file; one for photoRx and glitchRx together. Linking libjpeg-turbo statically, as glitchRx plans for its macOS build, leaves a single file with nothing to install beside it. What already keeps this easy, and should stay so: one binary with the web app inside, data in one folder (`~/.local/share/photorx`, `--data`), settings by flag or environment, no network calls, and data folders from any older version opening in a newer one.
- ○ **A haptic tick** on each decision: iOS 18's switch trick, Android's vibration; a setting (Phil, 2026-12-01: later).
- ○ **Redo**, if undo turns out to need it.
- ○ **Hardware keys as a theme** (style C in `~/.claude/patterns/keys.md`), a toggle in Settings; Phil will tweak the look first (2026-12-01).
- ○ A view-only mode for guests, before sharing the Cloudflare link widely
  (everyone with the token can change decisions today).
- ○ More RAW formats (Nikon, Sony, DNG), full RAW decoding.
- ○ Duplicates, multi-user, a desktop app (Tauri), a command-line tool,
  reading existing XMP sidecars into the index.
