# Brief: 0.14.0, exports, open folders, packages, deploys

Phil, 2026-12-06: "work on 0.14.0. Stop after each slice." The scope is
ROADMAP's 0.14.0. The exports were decided in the 0.13.0 brief
(`export-and-corrections.md`, decisions 5 and 6) and moved here; this
brief settles what that left open, puts everything in slices, and marks
the questions only Phil can answer. Those wait for their slice.

## Size

A big feature in parts: exports (a file-format change: two list formats
and a sidecar format, kept forever), a joint change with glitchRx
(folders), packaging, and infrastructure (prod and CI/CD). Each slice
stands alone and stops for review.

## Slices

| # | Slice | Who decides what is open |
|---|---|---|
| 1 | XMP sidecars and CSV / JSON lists, from Export | Done |
| 2 | The Linux desktop app (Tauri), from glitchRx's, installed on this desktop | Done |
| 3 | Contact sheet PDF | Done |
| 3a | Loupe bar as plain icons, click-away deselect, dialog backdrop dimmed | Done |
| 7 | Names and notices: Save as, `photorx-DATE`, Downloads folder, the saved notice | Done |
| 8 | Contact sheet fonts: heading and subheading, ten embedded fonts and Helvetica | Done (D-75) |
| 9 | Raw toolbox in the step pane on the desktop, grouped cards | Done (D-77) |
| 10 | The Lighting step: highlights, shadows, white and black point | Done (D-78) |
| 11 | The aperture icon | Done (D-79, B1 of the drafts) |
| 12 | While you wait: the working line, sharpen-in, sheen, busy buttons, the desktop opening at once | Done (D-80; the opening is M2) |
| 4 | Vignette and Grain render only the part on screen when zoomed | Done (D-81) |
| 5 | Folders the browser may open, both apps | Done in photoRx (D-76); glitchRx at the next handoff |
| 6 | Production on the desktop (the desktop app as the server), and CI/CD | Rescoped to 0.15.0 (below) |

Slices 7 to 12 came from Phil's options round of 2026-12-06 (the options
page, kept as `docs/options/2026-12-06-release-0.14.0.html`; it was shared
as https://claude.ai/artifact/AXejXJJ4GeWZerbtgY3AYr): "Your recs ...
Literally all your other recs", with these notes, and "wrap this into this
version's release".

- **3, A (the saved notice)**: plus a **Downloads folder** setting.
  It applies to the desktop app, where photoRx saves the file
  itself; a browser keeps its own download folder.
- **6 (the step's name)**: **Lighting**, Phil's: "Tone" reads as sepia and
  the like, and the name should keep its distance from other apps. The
  recipe id is `lighting`.
- **8, D (the desktop opening)**: no moving inner opening; the main blades
  move and open, as a real aperture's do (or the icon only spins).
- **7 (the desktop as the server)**: option C (both switches); its
  systemd part goes with slice 6.
- glitchRx gets the server switches, the waiting signals and the
  Lighting step, in its own look, at the next handoff.

**Names (slice 7).** A list's and a sheet's default name is
`photorx-YYYY-MM-DD` (it was the folder's name and the date); an edit's
download keeps its photo's name (`IMG_3026-edit.jpg`), as one photo's
name says more than the date. A taken name gets `-2`, `-3`, as Export
and the desktop app already do. The Save as field sits at the top of the
form, outlined; the extension follows the format.

The AUR package and macOS moved to 0.15.0 (Phil, 2026-12-06: "I need to
be at a desktop for that"; the Linux desktop app comes first).

Slices 1 to 4 are photoRx's alone and go first. Slice 5 touches
glitchRx, so it waits for the options round. Slice 6 changes the house's
machines and needs Phil at the keyboard for the `sudo` parts.

## Slice 1: sidecars and lists

**Problem.** The decisions made in photoRx (flags, stars, colors,
titles, captions, keywords) live only in its database. Another program
cannot read them, and there is no way to get a list of the photos out.

**Done looks like.** From Export, with the photos in view: write their
XMP sidecars into the data folder, and copy them beside the photos with
one `rsync` line; or download the photos as a CSV or JSON list.

**Decided (Claude, for Phil's veto):**

1. Export's sheet gets **What** at the top, a segmented control:
   **Photos** (today's copy, unchanged), **XMP**, **List**. Slice 2
   adds **Contact sheet**. The rest of the sheet changes with the choice;
   the title says what it does ("Write 120 sidecars", "Download a list of
   120 photos").
2. **XMP**: into `<data>/xmp/`, mirroring the library, named
   `<file name>.xmp` (D-4, D-13). Each sidecar: `xmp:Rating`, `xmp:Label`,
   `photorx:Flag`, `dc:title`, `dc:description`, `dc:subject`,
   `lr:hierarchicalSubject`, `photorx:Version` 1.
   - **Notes stay out**, although SPEC 9's table lists them: D-66
     (later) says notes are never exported, and these files are meant to
     sit beside the photos. SPEC 9's table is corrected.
   - Written only for a photo with something to say. One that has
     nothing now, but has an old sidecar of ours in `<data>/xmp/`, gets
     it removed: that folder is photoRx's own, so it always matches.
   - Photos whose file is missing are skipped and counted.
   - Each file is written whole and renamed into place, so a reader never
     sees half of one.
   - The sheet says where they went, and gives the line to put them
     beside the photos, which never replaces a sidecar already there
     (darktable keeps its edit history in one):
     `rsync -av --ignore-existing <data>/xmp/ <library>/`.
     Because of `--ignore-existing`, a sidecar copied once is not updated
     by the next run; the sheet says so. (A line without it would replace
     darktable's sidecars too, which share the name, so none is offered.)
3. **List**: CSV or JSON (a segmented choice, remembered), downloaded
   through the same download links as the editor's exports. One row per
   photo, in the order shown. Fields, fixed and documented in SPEC 9:
   `path`, `name`, `flag` (`pick`, `reject` or empty), `stars`, `color`,
   `title`, `caption`, `keywords`, `taken`, `camera`, `lens`, `shutter`,
   `aperture`, `iso`, `focal_mm`, `width`, `height` (as shown, after the
   orientation), `edited`, `missing`. Notes stay out (D-66).
   - JSON: `{"photorx_list": 1, "exported": "...", "photos": [...]}`,
     keywords as an array, empty fields as `null`.
   - CSV: RFC 4180, UTF-8, a header row, keywords joined by `; `. A CSV
     has nowhere to carry a version, so its header row is the contract:
     columns are read by name, and a later version only adds columns at
     the end (SPEC 9 records which version added which).
   - File name: the folder's name or `photos`, plus the date:
     `Trips-2026-12-06.csv`.

**Must keep.** Library files never change (sidecars go to the data
folder). Export's Photos mode works as now.

**Out of scope.** Reading our sidecars back in (keywords were read in once,
D-66); sidecars written beside the copies a Photos export makes (the
Sidecars switch copies the library's own, as now).

**Names for Phil's veto:** What, Photos / XMP / List, `photorx_list`,
`photorx:Flag`, `photorx:Version`, the CSV and JSON field names above.

## Slice 2: the Linux desktop app

**Done looks like.** photoRx in the application launcher, with its icon,
opening in a window of its own on this desktop; no terminal, no browser.

**As built (Claude; screen and names for Phil's veto):**

- `crates/photorx-desktop`, after glitchRx's (Tauri 2, the system's web
  view), with one difference: the app runs `photorx serve` as a child
  process instead of inside itself, because photoRx restarts itself in
  place when the library is switched (`restart.rs`), which would replace
  the whole app. The child keeps its process id and port through that.
- The server listens on `127.0.0.1` at a free port, with a new random
  token each launch, passed in the environment (not visible in `ps`).
- It uses photoRx's usual data folder (`~/.local/share/photorx`), or
  `--data DIR`. The first time, with no library chosen, the system's
  folder dialog asks for one.
- The server stops with the app, and the kernel stops it if the app is
  killed (`PR_SET_PDEATHSIG`). If the server stops on its own, the app
  says why (its last lines) and quits.
- Downloads (an edit's export, a list) are saved to the Downloads folder
  under a free name: the web view has no download bar.
- `just install-desktop` installs `photorx` and `photorx-desktop` into
  `~/.local/bin`, the icons and a launcher entry; `just uninstall-desktop`
  removes them (the data folder stays). `just desktop` runs a debug build
  on `./data`.
- The icon is photoRx's web app icon for now (Phil's call).
- Not yet: deb and AppImage bundles (the AUR package, 0.15.0, comes
  first), native Save dialogs.

## Slice 3: contact sheet

**As built (Claude; Phil, 2026-12-06: "Sheet is fine", "Can we do both
mm/in toggle?"):** Export's What gains **Sheet**. The margin is set in mm
or inches (a toggle beside it; the value is carried across). The heading
starts as the folder's name and the date each time; everything else is
remembered on the device. The sheet takes the grid's cells, so a stack
prints once, by its cover; a photo that cannot be read is a gray box. The
photos are the grid's 512 px thumbnails (about 170 dpi at an inch and a
half). Up to 2,000 photos a sheet. Details in SPEC 9 and D-73.

The plan, as written before:

As the 0.13.0 brief, decision 6: a PDF written by photoRx itself (no
library, no system tools); columns and rows per page, page size (Letter
or A4, portrait or landscape), the margin, file names under each photo
(on or off), and a heading (the folder's name and the date by default,
your own text, or none). Each photo is its grid preview as a JPEG inside
the PDF. Phil, 2026-12-05, also asked for the cell size set by hand and
"default or custom branding": the heading carries the branding, and the
cell size follows from the page, margin, columns and rows (setting both
would conflict), shown as a number while you choose.

## Slice 4: Vignette and Grain on a part

When zoomed, an edit with Vignette or Grain renders only the part on
screen, as the Pixel steps do. Each needs only a pixel's place in the
whole picture. Lens and Retouch still render the whole photo (they move
pixels). Checked by a test that a part and the same part of the whole
agree exactly.

## Slice 5: folders the browser may open (options round)

Today the folder browser (choosing the library, the export folder, Save
in) stops at the home folder. In production the photos are elsewhere
(`/gamehenge/photography`). The question for Phil is where the list is
set, since it is the line between what someone with the token may browse
and what they may not:

- **A.** In `config.toml` only (`browse = ["~", "/gamehenge/photography"]`),
  read at start. Changing it means editing a file on the server and
  restarting. Nothing in the page can widen it. *Recommended*: the
  token's reach is set by whoever runs the server, not whoever has
  the token.
- **B.** In Settings, as a list you can add to. Easier, but anyone with
  the token can open the whole disk to the browser.
- **C.** A command-line flag (`--browse /gamehenge/photography`, any
  number of times), like `--root`. The same as A, set where the service
  is defined (the systemd unit), visible in `ps`.

The same in glitchRx: the code is small, so each app gets its own copy,
with a note in both CHANGELOGs, until a shared crate exists (D-9).

## Slice 6: production and CI/CD

**Rescoped (Phil, 2026-12-06):** "my prod is ideally going to be the app
itself broadcasting from my desktop ... I kind of want to just install
from the aur myself and use its server". So production becomes photoRx
installed from the AUR on the desktop, used as any user would, serving
the LAN (option C's switches, or a systemd user unit). It moves to
0.15.0, which opens with the pipeline: a check workflow on every push
(`just check`), a release workflow on a tag (GitHub Release: source and
prebuilt tarballs, checksums), and the AUR package (`photorx`, perhaps
`photorx-bin`), pushed by hand for the first releases and by the release
workflow once proven. The old LXC's data folder moves to the desktop;
glitchRx gets the same pipeline. The text below is the earlier plan.

A brief of its own, with Phil, before any of it: where the library and the
data folder live on the desktop, how prod's data folder moves, and which
CI/CD option (ROADMAP lists three). Nothing on another machine changes
before then.

## Reversibility

Hard to undo once released: the sidecar fields and `photorx:Version`, the
list fields and `photorx_list`, the CSV file-name version, and the
config key or flag for slice 4. Everything else is screen layout.
