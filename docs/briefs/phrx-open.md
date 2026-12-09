# Brief: opening a `.phrx` from the desktop (0.15.2)

Built 2026-12-09 as SPEC D-86. One change from the recommendation below:
the loose rows are kept and reused, not dropped at the next start, since
the scan and the listings already leave them alone; a file changed on
disk since drops its edit here instead.

Asked by Phil, 2026-12-09: "I don't like one effect working in glitchRx
and not one here." Same as glitchRx's `.glrx`: double-click a `.phrx`
anywhere on disk and it opens in photoRx, on a Mac and on Linux.

Size: feature (no new screen; one server addition and two OS
registrations). Written 2026-12-09. Parity with glitchRx (D-65: each app
opens its own files), so no options round: nothing on screen is new.

**Problem.** photoRx's editor works on photos in the library's index; its
routes are `/api/photos/{id}/...`. A `.phrx` outside the library has no
id. glitchRx has no library, so a path is enough there. Also nothing is
registered with the OS (no `fileAssociations`, no MIME entry, no file
argument read at startup).

**Done looks like.**

1. A `.phrx` double-clicked in Finder or a Linux file manager opens
   photoRx (or the running one) straight into Edit, with its steps, on the
   original inside it.
2. Same for `photorx-desktop FILE.phrx` on the command line.
3. The file may be anywhere: Desktop, Downloads, a USB stick. The library
   and the file are never written by opening it.
4. Saving over the opened `.phrx` works (Phil, 2026-12-09: "it has your
   work and layers inside"), as Save over does today for a project
   photoRx wrote itself (D-54, `last_save_of` in api.rs). Opening a loose
   `.phrx` records it in the `written` table with its size and modified
   time, so the existing path does the rest: the save is written beside
   it and renamed over it in one step, and it is refused if the file
   changed on disk since it was opened. Export as a new file works too.
5. A `.phrx` inside the library opens that library photo: it is already
   in the grid and stays there (Phil, 2026-12-09).

**What the code needs.**

- **OS side, Mac:** `fileAssociations` for `phrx` in `tauri.conf.json`;
  `RunEvent::Opened` in `main.rs` (glitchRx 7e0add1), handing the path to
  the page through a one-shot launch slot and a `photorx-launch` event.
- **OS side, Linux:** `MimeType=` in the `.desktop` files, a MIME package
  entry (`application/vnd.photorx.project`, `*.phrx`) written by
  `install-desktop.sh` and shipped in the AUR package; the file argument
  read at startup, beside `--data`.
- **Server:** open a project by path. `photo_file` (api.rs) is the one
  lookup the 17 edit routes share, and it does `library.join(path)`:
  Rust's `Path::join` returns the argument itself when it is absolute, so
  a row whose path is absolute needs no change in those routes.
- **The hitch.** A loose file must not join the library. The scan marks a
  photo missing when it has not seen it (`scan.rs`, `in_scope`), and the
  grid and folder tree list from the `photos` and `folders` tables, so a
  row with an absolute path needs guards: left alone by the scan, and
  kept out of folder listings, search and counts.

**Recommendation (the agent's).** An "opened files" row in `photos`
under a hidden folder row, its path absolute, with three guards (scan,
listings, search). No schema change: an absolute path is the mark, so
no migration. Rows are made when a file is opened and are not shown in
the grid; they are dropped at the next start (a session, as in
glitchRx). The alternative, a table of its own, needs the detail, edit
and save routes to learn a second kind of id: more code for the same
result.

**Decided (Phil, 2026-12-09).** A loose file is a one-off session, not
added to the grid; one inside a library folder is the library photo; a
loose `.phrx` can be saved over.

**Open.** A `.phrx` inside the library that photoRx did not write on this
machine (copied in from another) cannot be saved over today: invariant 1
allows it only for files in the `written` table. Extending Phil's reason
("made by photoRx somewhere") to it means widening invariant 1 to any
`.phrx` photoRx can read. The original inside is kept byte for byte
(D-57), so the risk is small. The agent's recommendation: yes, with the
same unchanged-since-opened check.

A `.phrx` photoRx cannot read (corrupt, a newer version) says so in the
page's usual error, as glitchRx does.

**Slices.** (1) Server: open by path, the guards, tests (a read-only
fixture, an absolute path, a scan that leaves it alone). (2) The page:
the launch slot, the event, opening into Edit. (3) Mac registration and
the open event. (4) Linux registration, the file argument, the AUR
package. (5) `docs/macos.md`, the CHANGELOG, VOCAB, a SPEC D-number.

**Not now.** Other file types (a loose JPEG opened this way is a
different question: the cull mode has no home for it), and opening
several files at once (the first is taken, as in glitchRx).
