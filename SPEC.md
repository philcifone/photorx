# photoRx: Specification

How photoRx behaves now (the project is **Photoraxia**, as glitchRx's is
glitcharaxia). When behavior changes, update the section it belongs to;
there is no decision log to add to. The history lives in `docs/archive/`:
`decisions.md` (D-1 to D-87, which code comments cite as "SPEC D-n") and
`build-plans.md` (the plan each phase and release was built from). Plans
for what comes next are in `ROADMAP.md`; `VOCAB.md` defines the terms.

## 1. Goals and non-goals

Goals:

- Cull a large library fast, from a phone or a desktop, without importing it.
- Then edit: a light, non-destructive edit mode after culling (section 15).
- Keep every decision portable: a standard export (XMP, CSV, JSON) at any time.
- Be one binary and one data folder; trivially backed up and moved.

Non-goals (v1):

- Viewing and sharing galleries with others (Immich and PhotoPrism do that).
- Writing to the library, ever. That includes sidecars, renames, deletes and moves.
- Destructive editing. Edits are recipes replayed on the original, never new pixels in the library (section 15).
- Accounts and per-user permissions (D-3).

## 2. Invariants

Tests enforce these.

1. **The library's files are never changed.** Files under the library root
   are opened read-only. No code path renames, deletes or modifies anything
   there. The one thing photoRx may add is new files in the export folder
   the user chose, which may sit inside the library, never overwriting
   (D-36), with one exception: a file photoRx exported itself, unchanged
   since (its size and modified time as recorded), may be written over
   when the user chooses Replace or Save over (D-54); and so may a `.phrx`
   project being edited from its own steps, wherever it was made, while
   it is unchanged since it was opened (D-86). The project's original
   photo is carried over byte for byte (D-57). In production the library is also mounted read-only, as a second
   guard, with the export folder as a separate writable mount. At startup the server checks whether the library is writable
   (`statvfs`) and, if so, prints that the second guard is missing.

   **Import adds files.** When the user starts an import, photoRx may make new
   folders and new files under the library, in the folder the user chose,
   copied byte for byte from the card the user chose. It never replaces,
   renames or changes a file that was there. While a copy is being made it has
   a hidden name of photoRx's own (`.photorx-import-*`); it gets its real name
   only once it is complete and checked, in one step that fails if the name is
   taken. Those hidden files are the only ones in the library photoRx may
   rename or delete. The source is opened read-only: nothing on it is written,
   renamed or deleted. photoRx may mount a card, always read-only, when the
   user opens it; ejecting unmounts it and does nothing else.
2. **No import step.** Import is a way to copy files, not a way into the index:
   a copied file is found by the scanner like any other, and one copied by hand
   is its equal. The index mirrors the disk. A new file appears without a user
   action; a missing file is marked missing, never forgotten, so its decisions
   come back if it returns.
3. **Decisions outlive paths.** A rename or move keeps ratings, flags, labels,
   tags and notes (D-11).
4. **The cache is disposable.** Deleting `cache/` costs time, not data.
5. **No network calls at runtime,** no external fonts, scripts or analytics.
6. **Schema and file formats are versioned.** Old data folders always open.

## 3. Architecture

### 3.1 Process

```
browser / PWA / Tauri window
        |  HTTP, token cookie
photorx serve  (axum, tokio)
   |-- api        JSON routes, auth
   |-- assets     embedded Svelte build
   |-- index      scanner, watcher, SQLite access
   |-- media      decode, thumbnail, preview, EXIF, RAF preview extraction
   |-- export     copy, sidecars, lists, sheets, edits
        |                       |
  library (read-only)     data folder (read-write)
```

### 3.2 Repository layout

```
Cargo.toml            workspace
crates/
  photorx/            the binary `photorx`: server, index, media, export, edit
  photorx-desktop/    the Tauri desktop app, running `photorx serve`
  rx-develop/         photoRx's edit steps, shared with glitchRx
  rx-raw/             raw decoding, shared with glitchRx
web/                  Svelte 5 + Vite
site/                 the website
docs/                 hosting, macOS, briefs, options pages, the archive
```

### 3.3 Data folder

```
<data>/
  config.toml          the chosen library, the known ones, settings (D-41)
  photorx.db           SQLite, WAL mode: every decision (the first library's)
  backups/photorx-YYYY-MM-DD.db         its daily copies (D-24)
  looks/NAME.toml      the user's own looks, for every library (section 15)
  backups/before-schema-N.db            as it was before moving to schema N
  backups/before-shared-index.db        as it was before a merge (3.6)
  config-before-shared-index.toml       and the config
  libraries/2/photorx.db                each later library's own database (3.6)
  libraries/2/backups/                  and its backups
  cache/thumbs/ab/<fingerprint>-g.jpg    grid tier, 512 px long edge
  cache/thumbs/ab/<fingerprint>-p.jpg    preview tier, 2048 px long edge
  xmp/<mirror of the library tree>       sidecars, on demand (D-4)
  exports/                             default export target
  forgotten/NAME-library-YYYY-MM-DD.json  marks files (3.7)
  no-library/                          the empty stand-in, while there is no library (3.8)
```

**Backups** (D-24): `VACUUM INTO` on a read-only connection, so a backup never
blocks culling. Daily while the setting is on (checked hourly), one file per
day, today's replaced by "back up now", the newest 14 kept; other files in the
folder are left alone. `photorx backup [--data DIR] [--out FILE]` does the same
from the command line. To restore: stop the server, copy the backup over
`photorx.db`, delete `photorx.db-wal` and `photorx.db-shm` if present, start
it. An older backup opens like any old database (migrations bring it forward).

**Migrations.** An existing database older than the build is first copied to
`backups/before-schema-N.db` (N: the first version it moves to), which pruning
never takes; no copy, no migration. Each step is one transaction, so a failed
one leaves the database at the last version that worked.

**A panic stays small** (`sound.rs`). A handler that panics answers 500. Locks
are taken whether poisoned or not. A photo whose reader panics keeps an empty
header, its keywords unread, and is not tried again until the file changes. A
scan that panics ends alone; queued ones run. The desktop app runs one at a
time on the default data folder: a second start hands over its file.

Thumbnails are keyed by fingerprint, so a moved file keeps its cache. Rough size:
50 KB per grid thumbnail (5 GB at 100k photos), previews only for photos opened.

### 3.4 Scanner

The page, the log and the guides call a scan **indexing**, since scanRx scans film.

Built for 100k files on a ZFS pool, where reading every byte takes hours but
listing every file takes seconds.

1. **Walk** (stat only): path, size, mtime, breadth first, so the top of the
   folder tree appears within seconds and fills in downward (D-37). The scan
   has its own thread and database connection; it reads a batch of folders
   (2,000 rows or 200 ms) from disk, then writes it in one short
   transaction, so requests never wait on it. Each folder's photos are
   written together, so a folder that shows is complete. A scan can cover
   the whole library or part of it: one folder's files, or a folder and
   everything below it. It looks at 16 folders at once, since over a
   network each answer is waited for.
   - **Quick:** a folder's modification time changes when something in it is
     added, removed or renamed. Each folder keeps the time it had when last
     read (`folders.mtime_ns`), and a quick scan reads only those whose time
     differs. It does not see a photo written over in place.
   - **Full:** reads every folder.
   - The time is kept only once nothing about the folder is left to do. Not
     while it changed in the last 3 seconds, or a photo in it in the last
     minute; and if photos or subfolders were gone from it, only along with
     step 4. So a scan that is stopped, or dies, never hides a loss.
2. **Read headers** (worker pool): EXIF (date, camera, lens, exposure,
   orientation, dimensions) and the fingerprint. Only the first and last
   256 KiB of each file are read.
3. **Thumbnails** (worker pool, priority queue): whatever is on screen jumps the
   queue; the open folder goes next; the rest warms in the background at low
   priority. Full-size JPEGs must be read whole, so a full warm of a large
   library is an overnight job, and that is fine because it is never blocking.
4. **Reconcile** (`moves.rs`): a path that vanished is marked `missing_since`. A
   new path that matches a missing row takes over that row (a move), keeping its
   id and decisions. The match, in this order:
   - the name, size and modification time to the nanosecond (which renames and
     `mv` keep) of one missing photo and no other: no file is opened;
   - for copies, which share all three, the same place in a folder that moved;
   - the same size and fingerprint. Fingerprints are read before the transaction
     that marks and moves, 16 files at once, so saves never wait for the disk;
   - the same size and time, for a row that never had a fingerprint.

   A new path never takes over a row whose file is still present (that is a
   duplicate). Photos in an excluded folder are not candidates while that folder
   is there.

   **A renamed folder.** When every photo of a folder that is gone is at the same
   place in one new folder, what is kept by the folder's name follows, in the same
   transaction: excluded folders, Import's folder, files photoRx wrote there; then
   the libraries inside it in `config.toml`. The page says so once
   (`status.renamed`, until `POST /api/renamed/read`). If it is the open library,
   photoRx looks in the folder it was in, and starts again under the new name.

**Watching:** inotify (the `notify` crate), one watch per directory, added as
the scan first reads each folder, so the library is walked once and photoRx
answers before the walk ends. Events are debounced (a scan 1.5 s after the
last change, at most 10 s after the first), and read-only events (access,
atime) are ignored and do not extend the wait, or making a thumbnail would
trigger a rescan. A burst rescans only what it touched: the folder of each
changed file, and the whole of each folder created, renamed or removed
(D-37). What inotify misses (network filesystems, changes while photoRx was
stopped, folders past `fs.inotify.max_user_watches`; the server says when it
reaches the limit) is found by looking at the right moment, never by the
clock, so an idle photoRx leaves the disks alone:

| When | Looked at |
|---|---|
| a new library | all of it, once |
| photoRx starts, or someone is back at the page 15 minutes or more after the last scan | quick, the library |
| a folder is opened | that folder's own photos |
| an import | nothing: its photos are listed as they land (9.1) |
| Quick scan, This folder, Full scan (the arrows) | as asked |

One thread scans. What the watcher saw and folders just opened go ahead of a
scan under way, which waits for them, and for an import. Stop ends the scan
and those waiting: what it found stays, and nothing is marked missing. After
a scan that found anything, open cards are compared with the library again.
The GUI learns of changes by polling `GET /api/status` (every 5 s while the
page is visible, every second during a scan or an import). Its `generation` counter goes
up when a scan adds, moves or loses photos and when the header pass reads
capture dates (reload the open folder); `tree_generation` goes up with each
batch a scan writes (reload the tree).

**Supported:** JPEG, RAF, CR2 and DNG (raws developed in edit mode, 15.9),
PNG, WebP, TIFF, BMP, AVIF, Photoshop `.psd` and `.psb` (the flattened
picture), glitchRx `.glrx` and photoRx `.phrx` projects (their finished
picture), and scanRx `.snrx` film frames (their positive's preview; 15.5).
Projects never stack, and wear a label by default. Other files are not listed. One of
these that cannot be read, being damaged or an unusual sort, shows as its name, and Edit
says that photoRx cannot open it. Hidden files, the data folder and
`@eaDir`-style system folders are skipped.

### 3.5 Images

- **JPEG:** libjpeg-turbo, decoding at 1/2, 1/4 or 1/8 scale straight from the
  DCT (much faster than decoding full size and shrinking), then a quality
  resize to the tier size.
- **RAF:** read the header, seek to the embedded JPEG, then as JPEG.
- **CR2** (Canon, added 2026-11-30 for Phil's 6D files): a TIFF file whose
  first IFD points at a full-size JPEG and holds the orientation. Other
  TIFF-based RAWs (NEF, ARW, DNG) keep previews in other IFDs; added per format
  when a real file is at hand. CR3 is a different container (ISO-BMFF) and needs
  its own reader.
- **Orientation** is applied when the thumbnail is made, so the browser never
  has to.
- **Color:** the source's ICC profile is copied into each thumbnail, and the
  browser color-manages it. Display P3 and Adobe RGB photos look right without
  converting pixels. (glitchRx's ICC code replaces this when it is shared.)
- **Loupe at 100%:** a JPEG's original bytes are served as they are; a RAF's
  embedded preview is served as is.
- **Limits:** a pixel-count cap before decoding (decompression bombs, the same
  hole glitchRx's `docs/hosting.md` lists).

### 3.6 Libraries inside a library

A library inside another has no database of its own: it is a **view** of the
outer one's, the paths under one folder. So there is one set of marks, whichever
is open, and nothing to scan when the inner one is opened.

- `config.toml` (version 2) gives each library the `folder` its database is in
  and, for one inside another, `inside`: where it is in the outermost library.
  `removed = true` is a library taken off the list whose database is kept.
- The database, the scanner and `watch` use paths from the outermost library's
  top folder. The page only ever sees paths from the top of the open one
  (`view.rs` turns one into the other), with nothing above it: the folder tree,
  search, scans, keywords and Import are the open library's own. Renaming or
  deleting a keyword there leaves the photos outside it alone.
- Loose `.phrx` projects belong to every view. Import compares a card with the
  whole index.
- Excluded folders are one list, on the index; an inner library shows and changes
  its part. A folder that is or holds a library cannot be excluded. Import's
  folder is each library's own (`import_dir:<inside>` in `settings`).
- A folder the outer library excludes, or a hidden one, is not in its index: as a
  library it gets a database of its own.
- **Remove** takes a library off the list and deletes nothing; added again, it
  has its index and marks. **Forget** (3.7) is for one that was removed.

**Merging** (`share.rs`). At every start, each library that lies inside another
and still has its own database is merged into the outer one's:

1. Copies of both databases and of `config.toml`. No copy, no merge.
2. One transaction in the outer database, reading the inner one from its copy:
   the photos it lacks (what was read from their files included), then its
   layouts (as new ones, with their photos, exported files and the layouts placed on
   them), then the marks, then a row in `merged`.
3. `config.toml`, in one step; then the `merged` row goes.

A mark beats a blank; where both have one the later change wins, for the flag,
stars, label and each text on its own; of two edits, the later; keywords are added
together. Stopped in 2, the next start does it again; between 2 and 3, only 3 is
left. The inner database stays in its folder, unused. If a merge fails, the
libraries stay apart and the log says why. `photorx merge --dry-run` says what
would be done, trying it on copies.

### 3.7 Forgetting a library, and its marks file

**Forget** deletes a removed library's index and backups. It is refused while a
library that shares the index is on the list. A **marks file** is written first
(`marks.rs`), counted against the database, read back and compared; no file, no
forgetting. It stays in `<data>/forgotten/`.

- JSON, `{"photorx_marks": 2, "library", "written", "excluded", "import_dir",
  "libraries", "photos", "layouts"}`. A photo has its `path`, `size` and `fingerprint`, then
  what it has of `flag`, `stars`, `label`, `title`, `caption`, `notes`, `keywords`,
  `edit` (setlist and editor state, as in the database), `saved` (files written
  from it), and when each changed (Unix ms). A dupe comes after its photo, with the same
  path and its `dupe` (`number`, `made`). A layout has its page as the database holds it, its
  photos by path (and a dupe's number), and the files it was exported to.
  Version 1, without layouts, is read; a newer one is refused.
- **Restore** puts one back into the open library. What is left to place waits in
  `restoring.db` beside the index, across restarts: after each scan, photos with
  the same path and size get their marks; after each header pass, those with the
  same fingerprint. The rule is the merge's (3.6), so a newer mark stays. A photo
  nobody has marked since gets exactly the keywords it had. Each photo is placed
  once. When the library is scanned and read, `status.restoring.missing` names
  what was not found, until `POST /api/restored/read`; the file stays.
  The layouts come last, once every photo was looked for: one that was not found is in
  the index as missing, so its layout names it and has it again if it comes back.
- A file sent from a browser joins the others, without its `saved` lists: they
  are what lets photoRx write over a file (section 2).

### 3.8 Adding a library, and having none

The page for adding one (`AddLibrary.svelte`, `adding.rs`) lists the folders in
the chosen folder, a level at a time, read from the disk. What is chosen goes into
the new library's database before `config.toml` names it, and so before the first
scan: folders to exclude, which are then never read; folders to be libraries too
(3.6); a marks file to put back (3.7). A folder that is or holds a library cannot
be excluded. One inside a known library has nothing to choose.

- **No library:** `serve` without `--root` and with none chosen starts all the same,
  on an empty stand-in, `<data>/no-library/`, removed at the next start with a real
  one. `library.state` in the settings is `none`, and the page asks for a library.
- **Folder not found:** the chosen library's folder is not there, and it has no
  index yet to open without it (3.9). The state is `gone`. photoRx looks every 3 seconds and restarts with it once it is there.
  `POST /api/library/moved` takes its new place: the paths in `config.toml` follow,
  those of the libraries in it too, and those in `written`. Refused if none of 200
  of its photos, picked at random, is there. With `--root`, a missing folder still
  stops the start.
- **Places** (`browse.rs`, `drives.rs`): the folder browser opens home, the folders in
  config's `browse`, the open library, and the drives connected to the computer:
  network shares and disks of their own, from the kernel's list of mounts at each
  request (`/Volumes` on a Mac). Never one mounted in a system folder, except under
  `/run/media`, nor a camera card (removable, with a DCIM folder): Import has those, and
  a card is only read. `hide_drives = true` in `config.toml`, or Connected drives in the
  desktop app's Settings, leaves the drives out. photoRx connects no drive itself.
- Removing the library in use restarts photoRx with another, or with none.
- Before the page goes to another library, a waiting edit is saved, and until it
  has gone nothing can be done on it: photo ids belong to one library.

### 3.9 A library whose drive is not there

A USB disk pulled out, a NAS that is off (`away.rs`, `reach.rs`). The index is in the
data folder, so it opens and stays open: the folders, the thumbnails made before,
stars and edits all work. `away` in the status says why, and names the external drive
where the folder's path does (under `/run/media`, `/media`, `/mnt` or `/Volumes`). The
page says the same for all three, until OK or until the drive is there:

| `why` | the library's folder |
|---|---|
| `missing` | is not there, or cannot be opened |
| `empty` | is there with nothing in it, though the index has photos: where a drive is connected, without the drive |
| `silent` | gave no answer in 10 seconds, as a network share does when its computer is off |

- **Nothing is marked missing.** The folder is looked at before each scan, and again
  before a scan marks anything, so a drive pulled out halfway loses nothing.
- It is asked after every 5 seconds while a page is open. Once it is there, a quick scan
  runs and all goes on, with no restart.
- A photo that has to be read from its file answers 503 at once. An import is refused:
  it would land in the empty folder.
- `POST /api/library/moved` works meanwhile, for one that was moved (3.8).
- **Nothing is called safe unseen.** The page behind Find it says how many photos have
  stars, texts or edits only after `GET /api/library/kept` opened the index from the disk
  again, SQLite's `quick_check` passed, and they were counted. Else it says nothing of
  them, and a failed test goes to the log.
- **Nothing waits for a silent drive.** What may lie on another drive is asked on a
  thread of its own, for 10 seconds at most (2 for what Settings shows beside other
  things). While one question has no answer, no other is asked about that path.

### 3.10 Dupes

A **dupe** is one more entry in the index for a photo's file, with an edit, flag, stars,
label, texts and keywords of its own. No file is made, read or changed for it, so it
works on a read-only library.

- `POST /api/photos/{id}/dupe` makes one and answers with it; it starts with all the
  photo has at that moment. A dupe's dupe is one more of the same file.
  `DELETE` removes a dupe with its edit and marks, never the file's own entry (404). Its
  place on a layout stays, empty.
- It is a row of `photos` with `dupe_of` (the file's own row) and `dupe_no`, and its name
  is the file's with the number: `DSCF0861-dupe_1.RAF`. Exports take that name. What is
  known of the file (path, size, fingerprint, whether it is missing, EXIF) is kept the
  same as the file's own row by a trigger, so scans, moves and the header pass see only
  that row. A dupe's `first_seen` is when it was made, and tells it from the file's others
  when libraries are merged (3.6) or marks restored (3.7): all are kept, one whose number
  is taken getting the next.
- Of a `.phrx`, it starts with the file's own steps (or the changes held here) as its own
  edit, and is never saved over that file: Save over is not offered, and the file being
  saved or replaced leaves the dupe's edit alone. A `.snrx` is as any photo. A `.glrx` has
  none (403), as it is not edited here. A dupe exports as a `.phrx` as any photo does.
- It has no sidecar (section 9): a sidecar is of a file, and has what the photo has.
- In the page: Duplicate under a photo, or for the strip's, in the grid on the strip's
  tab (the photos with the outline, or with none all), by a right click (a selected photo
  stands for the selection), and Ctrl+D; of a RAW and JPEG shot, the file Edit opens. Edit's
  Export has Create a dupe: it starts from the edit as it stands, which stays open. In the grid dupes fold into their photo's cell (section 7).
  The open bottom bar says whose dupe one is, and removes it.

## 4. Data model

SQLite, `PRAGMA user_version` for the schema version, migrations in code.

```sql
folders     (id, path UNIQUE, parent_id, mtime_ns)
photos      (id, folder_id, path, size, mtime_ns, fingerprint,
             content_hash NULL, kind, width, height, orientation,
             taken_at, camera_make, camera_model, lens, iso, aperture,
             shutter, focal_mm, first_seen, last_seen, missing_since NULL,
             dupe_of NULL, dupe_no NULL,   -- 3.10
             UNIQUE (path) WHERE dupe_of IS NULL)
decisions   (owner_id DEFAULT 1, photo_id, flag  -- -1 reject, 0 none, 1 pick
             rating 0..5, color NULL, title, caption, notes, updated_at,
             PRIMARY KEY (owner_id, photo_id))
tags        (id, parent_id NULL, name, UNIQUE (parent_id, name))
photo_tags  (owner_id, photo_id, tag_id)
collections (id, owner_id, name, filter_json, filter_version)
```

Paths are stored relative to the top folder of the outermost library (3.6), so moving the whole library to a
new mount point is a config change. Every decision change also bumps
`updated_at`, which later lets exports be incremental.

## 5. HTTP API (prototype subset)

| Route | Purpose |
|---|---|
| `GET /` and assets | the embedded GUI |
| `GET /api/folders` | the root folder and its subfolders, with photo counts and totals |
| `GET /api/folders/{id}` | one folder and its subfolders: the tree, a level at a time (D-37) |
| `GET /api/folders/{id}/below` | every photo in the folder and below it, by capture date, as newline-delimited JSON in chunks (D-39) |
| `GET /api/photos?folder=&cursor=&limit=` | a page of photos with their decisions |
| `GET /api/photos/{id}` | one photo: EXIF, decisions, title, caption, notes, keywords; with `?depth=true`, the bits per channel an edit runs at |
| `GET /api/thumb/{id}?tier=g\|p` | thumbnail or preview (immutable, cached by fingerprint) |
| `GET /api/original/{id}` | the original bytes (loupe at 100%) |
| `GET /api/status` | the scan under way (why, how, where, how far), how the last one went, whether the library's drive is there (3.9), change counters |
| `POST /api/rescan` | `{look, folder}`: `quick` (also with no body) or `full`; the library or one folder and all below it. `{back: true}`: only if it has been 15 minutes |
| `POST /api/rescan/stop` | stop the scan and those waiting |
| `POST /api/renamed/read` | the notice about renamed folders was read |
| `POST /api/folders/{id}/look` | a folder was opened: look at its own photos |
| `PATCH /api/photos/{id}` | set flag, rating, color, title, caption, notes; `keywords_add` and `keywords_remove` lists (D-66) |
| `PATCH /api/photos` | the same for several photos at once, all or none, each with its own change (D-22) |
| `POST`, `DELETE /api/photos/{id}/dupe` | make a dupe of a photo; remove one (3.10) |
| `GET /api/keywords` | every keyword with how many photos on disk have it (D-66) |
| `POST /api/keywords/rename` | `{from, to}`: rename a keyword and those under it on every photo of the open library; onto one that exists, a merge |
| `POST /api/keywords/delete` | `{path}`: take a keyword and those under it off every photo |
| `POST /api/keywords/of` | `{ids}`: the keywords on any of these photos (a selection), each with the ids that have it |
| `GET /api/keywords/photos?path=` | the photos (on disk) with a keyword or one under it: the filter |
| `GET /api/search?q=&folder=&below=` | the photos in a folder (or in it and below it) whose path, title, caption, notes, keywords, camera or lens match every word (D-68) |
| `GET /api/fonts`, `POST /api/letters` | the fonts, each name drawn in it; texts as outlines, for the page to draw (section 15.2) |
| `GET`, `PATCH /api/settings` | the settings, with the library, export and backup cards |
| `GET /api/dirs?path=`, `POST /api/dirs` | list a folder in a place the folder browser may open (3.8), or make one there (D-76); with `library`, in the library alone, paths relative to it |
| `PUT /api/browse` | `{folders, drives}`: the folders beyond home the browser may open, and whether connected drives are offered; the desktop app's window only (D-76) |
| `POST /api/library` | switch to a library (`{known}`), or add one (`{path}` from the folder browser, with `excluded`, `inside` and `restore`, 3.8), then restart in place (D-41) |
| `GET /api/library/look?path=&at=` | a folder that may become a library: the folders in it, those that are libraries, its marks files |
| `POST /api/library/moved` | `{known, path}`: a library's folder is somewhere else now |
| `GET /api/library/kept` | how many photos have flags, stars, labels, texts or edits (not keywords, mostly read from the files), once the index was read back and tested; null if it was not |
| `DELETE /api/library` | take a known library (`{known}`) off the list; its index stays (3.6) |
| `POST /api/library/forget` | delete a removed library's index and backups, never its photos, after writing its marks file (3.7) |
| `GET`, `PUT /api/marks`, `GET /api/marks/{name}` | the marks files; add one; download one |
| `POST /api/marks/restore` | `{name}`: put one back into the open library |
| `POST /api/restored/read` | the notice about it was read |
| `GET /api/cards` | the cameras' cards in this computer: found, ready or ejected, and how many new photos (section 9.1) |
| `POST /api/cards/{id}/open`, `/eject` | mount a card read-only and read it; unmount it |
| `GET /api/cards/{id}/photos`, `/thumb?path=` | what is on it, each new, here or deleted before; a small picture |
| `GET`, `POST /api/import` | the running or last import; start one: `{card, files, into, name}` |
| `POST /api/import/again`, `/cancel` | carry on with what is left; stop |

Pages use a cursor, not offsets, so a 10,000-photo folder pages cheaply.

### 5.1 The log

`crates/photorx/src/logs.rs`, through `tracing`; kept the same as glitchRx's.

- **Where:** stderr, which systemd keeps in the journal. The desktop app's
  own server (`serve --desktop`, not run by systemd) also writes
  `~/.local/state/photorx/photorx.YYYY-MM-DD.log` (`$XDG_STATE_HOME`; macOS:
  `~/Library/Logs/photoRx/`), a new file each day, the last 7 kept, in a
  folder only its owner can read. Nowhere else.
- **What:** the start, scans, the header pass, exports and saves, backups and
  database updates, refused sign-ins with their address, panics, and requests
  that failed or took a second. Every request at debug.
- **How much:** info; `PHOTORX_LOG=debug`, or a part of it
  (`photorx::headers=debug`).
- **Never:** the token, the desktop app's key, cookies, a URL's query, a
  download link's id, a photo's contents, titles, captions, notes, keywords. An error's text goes
  into the log, so it must not repeat any of these. `tests/logs.rs` checks.

## 6. Access and deployment

- **Token** (copied from glitchRx): `--token`, `--token-file` or
  `PHOTORX_TOKEN`; a bare `--token` generates one and prints the full URL.
  `?token=...` sets an HttpOnly, SameSite=Strict cookie and redirects to the
  clean URL. Compared in constant time. Behind an HTTPS proxy
  (`X-Forwarded-Proto: https`, the first name when there are several) the
  cookie is also Secure, under its own name (`__Secure-photorx_token_PORT`):
  a page over plain HTTP cannot replace a Secure cookie, so one shared name
  would stop that host signing in at its LAN port. Either name signs in.
- **Local only:** `--host 127.0.0.1` and no token.
- **LAN / WireGuard:** `--host 0.0.0.0 --token`. The startup banner lists every
  address, as glitchRx's does.
- **PWA:** a manifest and icons, so it installs to an iOS home screen.
  Service-worker features need HTTPS; over plain LAN HTTP it still installs and
  runs standalone. The top bar is `position: fixed`: iOS draws a bar that is
  part of the layout blurred when a home-screen app starts.
- **Production:** the desktop's pacman package, its server run by the Keep
  running user service (`photorx.service`).
- **On a server:** a container, systemd unit, env file, library bind-mounted
  read-only, data folder on its own ZFS dataset (snapshot it). On bare metal the
  unit's `ReadOnlyPaths=` gives the same second guard without a container.
  Units are `Type=notify`: once listening, the server sends `READY=1` and
  `STATUS=photoRx X.Y.Z, serving <library>` (sd_notify), again after a
  restart in place, so `systemctl status` shows the running version.
  A Docker/Podman image as well, since the brief says container.
- **Phil's own server:** `docs/hosting.md` section 2. Port 4242 by default,
  beside glitchRx's 2323 (D-15).
- **Desktop:** `crates/photorx-desktop`, a Tauri wrapper as
  `glitchrx-desktop`, running `photorx serve` on `127.0.0.1` (D-72).
- **Dev:** `photorx serve --root ~/Pictures --data ./data --host 0.0.0.0
  --port 7979 --token`. `./data` is gitignored.

## 7. GUI

Layouts go through an options round before they are built
(`~/.claude/feature-design.md`). This section lists what must exist, not where.

Views:

- **Folders:** the tree as it is on disk, with counts. Opening a folder shows
  its subfolders that hold photos as a list above its own photos, so a folder
  with no photos of its own (`upload/`) leads somewhere. There the filter rows
  rest, dimmed, under the list, so every folder's page looks alike. The list's
  first row opens every photo below; its chevron folds the list away,
  remembered for each folder on that device (`lib/folded.svelte.ts`).
  In the list, a folder's row opens its page and its subfolders in place; its
  chevron, at the left, only opens or closes those.
  The open folder's row is darker and its icon lit, and it and its parents
  open on the way in.
- **The head** is the same on every page: the top bar, with photoRx in its name
  tab (a tap goes to the folder list), and the breadcrumbs in a row under it
  (`Crumbs.svelte`, `lib/crumbs.ts`): Folders, each folder on the way, and an
  open photo last. Every step but the last goes there; the one a photo was
  opened from goes back, so the grid keeps its place and filter. A path too
  long scrolls sideways, starting at its end. The folder list and All photos
  have no breadcrumbs; a photo opened from All photos has them, and says its
  folder. While you wait for something longer than a second, the row says what
  instead, how far along it is where that is known, and has an X where it can
  be stopped (`WaitRow.svelte`, `lib/waits.svelte.ts`). Compare and a phone's
  crop screen cover the head. On a phone the
  arrow on the name tab pulls down a menu (`PullTab.svelte`): all folders, the
  theme, Settings, the version.
- **Grid:** thumbnails of one folder or one filter. Virtualized (only visible
  rows are in the page), so "all 100k photos" scrolls as smoothly as one folder.
  Thumbnails load five at a time from the grid's own queue (`thumbqueue.ts`):
  those in view first, then the nearest. One that scrolls away is dropped, and
  while the grid flies past nothing new is begun.
  Badges for pick, reject, stars and color on each cell (D-28).
- **Stacks** (D-22): files of the same shot (`DSCF0007.RAF` and
  `DSCF0007.JPG`, same folder and base name) show as one cell. A decision on a
  stack applies to the stack. A small format label on the cell says what it
  holds, and tapping it shows each file. Closed, Edit and Turn work on the raw,
  unless only the JPEG has an edit already; the cell shows the JPEG until the
  raw has an edit, then the raw. To edit the JPEG, open the stack first.
  On purpose: the two are one picture in two files, so they are never rated apart. Only
  a camera raw and its JPEG: any other files named alike (a TIFF and a JPEG saved from
  it) are pictures of their own. A burst's frames are different pictures, each with its
  own marks.
- **Dupes** (3.10) fold into their photo's cell, or its stack's, under a badge of their own
  at the bottom right: a copy icon, with how many past one, and on a dupe its number. It
  unfolds them after the photo, apart from the RAW and JPEG label. They are never decided
  with the photo. A filter that only a folded dupe matches shows the dupe; the Dupes
  filter (`dupes=1`) shows dupes alone.
- **Loupe:** one photo, full screen, prev/next, pinch and 100% zoom.
- **Bottom bar** (`InfoBar`): one bar along the window's foot, for the grid
  and the loupe: a chevron at its left end, then the photo's name, size,
  format and file size (a phone leaves the size out; a closed stack gives its
  files instead, `DSCF0007.RAF & .JPG`), and in the loupe a lit
  aperture at its right end if the photo is edited. The chevron, a tap on
  the bar, or I opens it to the info panel (`ExifPanel`: title, caption,
  keywords and notes to edit, then the EXIF and file details); K opens it
  with the cursor in the keywords. Its line rides up as the drawer's front,
  as the editor's does (15); on a desktop the
  panel stands in columns.
  - It covers nothing once open. The loupe's photo and cull bar move up with
    it. It passes over the grid, which gives up the room when it arrives, and
    scrolls only if the current photo would be hidden.
  - It has a set height, and stays open from photo to photo and between the
    grid and the loupe; open or closed is remembered per device. Escape
    closes it first.
  - In the grid it shows the current photo, or opens on the first in view.
    While it is open a finger's tap works as a click: it shows that photo,
    and a second tap opens it. Closing it on a phone clears the ring.
    Starting select mode closes it; it can be opened again there.
    With no photo chosen its line reads Metadata & Keywords.
- **Compare:** two up, side by side.
- **Turn:** a key on the loupe's cull bar and the select bar, before Undo,
  turns the photo (or every selected photo) a quarter turn clockwise
  without opening Edit. The file is never touched: the turn goes into the
  photo's edit as the crop screen's would (15.6), moving its crop, masks
  and spots; a photo with no edit gets one holding only the turn. Undo
  puts each edit back exactly as it was, unless the photo was edited since
  the turn: that edit is kept, and undo says so. In a stack, the file Edit opens.
- **Selecting by touch:** a finger held 0.6 seconds on a photo starts select mode with
  that photo; there, held and slid, it adds the run it crosses. The page scrolling
  ends a hold, and none starts in the right 30 px, an iPhone's scroll bar.
- **Filter rows** (flag, colors, keyword; stars, and edited, layouts, dupes) and the **Find** sheet
  (D-68). Edited, the badge's aperture, shows photos with a saved edit; a stack or
  burst counts if any of its files has one. While any is on, the top bar's count ("12 of
  458") is a key that takes them all off; on a phone beside the film key, an icon.

Culling keys (Lightroom-like, because they are familiar; D-5):

| Key | Action |
|---|---|
| P / X / U | pick / reject / clear flag |
| 0 to 5 | stars |
| 6 / 7 / 8 / 9 | red / yellow / green / blue label |
| Shift + 6 | purple label (D-28) |
| Shift + P / X / U / 0-5 | apply once and advance, whether auto-advance is on or off |
| Left / Right | previous / next (in the grid, Up / Down by row, Home / End) |
| Space or Enter | toggle grid and loupe |
| Escape | close the loupe; in the grid, clear the highlight |
| Ctrl+A (Cmd+A) | in the grid, select every photo shown (D-68) |
| Shift + arrows | in the grid, grow the selection from where it began (D-68) |
| / | open Find, the cursor in its field (D-68) |
| Z | 100% zoom |
| ] / [ | turn right / left (Turn, above), the photo or the selection |

Auto-advance is a setting. Phone gestures in the loupe (D-33): side taps
move, a double tap picks, a flick down rejects.

States to cover for each view: empty library, scanning, thumbnail not yet made,
unsupported file, missing file (moved or unmounted), 10,000-photo folder,
320 px phone to wide desktop, light and dark, touch / mouse / keyboard.

Style: D-18 to D-21. Stars are visible on grid cells and in the loupe (D-5).

Windows share one head (`.window-head`, `app.css`): X at the left, the title,
and the green key at the right that does it (red for a delete). X and Escape
leave everything as it was: Settings and a selection's keywords are sent only
by Save, and Find goes back to the filter it opened with. At once, without
Save: the theme, switching or deleting a library, a backup, and what other
devices may reach. A window with nothing to save (the keyword list)
has only an X, at the right. An X is never outlined.

**Settings** is in categories, each a card with its icon and heading (`rx-ui`'s
`CategoryPage`), with a row of their icons to jump by on a phone and a list of
their names beside the page on a desktop. What a part is about is behind its (i),
and an error stands in the part whose key was pressed.

**Messages:** each kind has one look (`rx-ui`'s `NoticeCard`, `AskWindow`,
`Problem` and `Empty`).

- **News** (saved, duplicated) is a card at the foot of the window
  (`Notices.svelte`, `lib/saved.svelte.ts`) that goes by itself after 5 seconds, or at a
  tap. **What failed, and what you should know,** is the same card until OK, over
  whichever page is open by then. The cards stand above the bars at the foot, never
  on them: a bar is marked `data-foot`. A picture that could not be drawn is said only
  until one can.
- **Waiting** is the working line under the head: it glides, or fills as far as the
  work is (an export, an import, a card being read). In words after a second, in the
  breadcrumbs' row, or on a card where a page has none. A window has its own bar.
- **A question** is a window with its keys at the foot; red is for what cannot be
  undone. Small things ask on the key itself (`ConfirmKeys`).
- **What is wrong in a form or window** is a red line with an icon, by the key or the
  field it is about.
- **An empty page** has an icon, a sentence and the key that helps; a list or a panel
  keeps one small gray line. Only a folder that cannot be shown puts an error there.
- **The sign-in page** says when a token was wrong.

Depth, the family's look (`rx-ui`'s `depth.css`, shared unchanged; photoRx's
own differences in `web/src/depth-photorx.css`):

- **Raised:** the filter, cull and select bars, dialogs, floating panels and
  menus; half as high, the cards in a dialog and the editor's step cards.
- **Sunk:** the tracks of segmented controls, text fields, dropdowns, the
  editor's film strip. The info panel's title, caption, keywords and notes
  are plain text until written in, then sunk.
- **Wells:** the folder list and the windows' bodies scroll over a darker
  floor, and the bars above and below cast a shade over what scrolls, in
  place of a hairline. Not the floating menus or the photo grid. The edit
  pane is that floor's color from its handle down (`.one-pane`): its cards
  pass under the handle, or a tool's header, with a short fade.
- **The filter bar's keys** stand on its deck, all one height, with no well.
- **Keys:** every button with a word on it, the filter, cull and select
  bars' buttons, Find's values. Pressed, a key's cap goes down; on, it is
  tinted and stays level. The green ones, and the green tabs, are domed.
- **Corners:** keys 6 px, fields and cards 8 (`--radius`, `--radius-lg`),
  windows and a phone's sheet 14 (`--radius-window`).
- **Folder lists** are one card and one row (`FolderRow.svelte`): the tree,
  the open folder's subfolders and the folder picker. The card is a raised
  plate with a light line round its edge; grooves part the rows; a row
  pressed, or the one the grid shows, sinks in. In the folder picker a chevron
  at the right leads into the folder; in the tree one at the left opens it in
  place. The lists lie on the same neutral gray as the grid. Beside the grid,
  the tree's width is set by dragging the divider, the same one the editor's
  panel has (`Splitter.svelte`): 200 to 640 px, leaving the grid 360,
  remembered on that device.
- **The smush line** is a flat line; its handle is a key, green while held.
  Held above where it starts it stays put, and follows again from there; with
  kept steps it goes up to the top of the Steps card, to unsmush. While it is
  dragged every card and group folds to its header, and opens again as it was.
- **The Steps card** is the list's title bar (rx-ui's `ListBar`): its name, the
  keys that fold every card and edit the list, and, under the name, what is
  smushed; a tap there opens the card on the smushed steps and Unsmush.
- **One step's card is open at a time:** opening one folds the others and
  slides it to the top of the pane, or as near as the list can scroll. A step
  just added comes in open, the same way; steps that arrive together (a
  setlist, a saved edit) and copies come folded. The title bar's fold key opens
  them all or folds them all. Folding a card ends the work on the photo that
  was started from it (its mask, spots, pieces, a waiting pipette). Groups fold
  on their own.
- **A key whose icon is its light** is dim green at rest, glows when on, and is
  gray only when it cannot be used.
- **Flat:** bare icons, word links, other rows, and whatever floats on a photo.
- **A color channel's key** (Curves, Levels) is a light in its color, without
  its name (rx-ui's `ChannelLed`): lit when the channel is changed, dark when not.
- **Color labels** on keys are a ring; on, the circle fills and glows.
- **Photos are never shaded.** In the grid each casts a shadow on the stage,
  drawn outside it. In the photo view and edit mode the head's shadow lies
  under the photo. The stage is a neutral gray: `#c8c8c8` in light,
  `#2f2f2f` in dark.
- **Under a photo in the grid,** a dark pill holds its flag, its stars and, if it
  has an edit saved, a softly lit aperture.

## 8. Metadata

Keywords are hierarchical (`places/philly`). Title, caption and notes are plain text. All of it lives
in SQLite, never in the file.

Schema 6 (D-66): `keywords (id, path)`, the path unique without regard to
case (SQLite's `NOCASE`, ASCII letters); `photo_keywords (owner_id,
photo_id, keyword_id)`; `photos.keywords_read`, when the file's own
keywords were read in. A keyword is cleaned before it is stored: levels
split on `/`, trimmed, runs of spaces made one, empty levels dropped; at
most 10 levels of 100 characters. Title 200 characters, caption 2,000,
notes 10,000; an empty text is no text. Removing a keyword from a photo
removes exactly it, never those under it; a keyword no photo has is
dropped. Rename and delete act on a keyword and everything under it.
Photos that have gone missing keep their keywords but are left out of the
counts.

## 9. Export

**Selects:** the current filter's photos to an output folder; with several
selected in the grid, or in select mode, those alone.

- Copy by default. A clone (`copy_file_range`, which ZFS 2.2+ can turn into a
  block clone that takes no extra space) is tried first.
- Hard links only work when the output is on the same mount as the source, which
  a read-only bind mount prevents; offered only when it can work.

**XMP sidecars:** on demand (D-4), into `<data>/xmp/`, mirroring the library tree
and named `<file name>.xmp` (D-13). Nothing is ever written next to the
originals; in production the library is read-only anyway. The export screen says,
in plain words, that the sidecars were saved in the data folder, not with the
photos, and gives the command for anyone who wants them there. It copies only
files that do not exist yet, so a sidecar another program already keeps beside a
photo (darktable keeps its edit history in one) is never replaced:

```
rsync -av --ignore-existing <data>/xmp/ <library>/
```

Mapping (D-12; photoRx's own choices, using standard fields where one fits):

| photoRx | XMP |
|---|---|
| Stars | `xmp:Rating` 0 to 5 |
| Pick / reject | `photorx:Flag` = 1 / -1 |
| Color | `xmp:Label` = red / yellow / green / blue / purple |
| Keywords | `dc:subject` (flat: each keyword and each of its levels) and `lr:hierarchicalSubject` (levels joined by `\|`, D-66) |
| Title / caption | `dc:title` / `dc:description` |
| Version | `photorx:Version` = 1 |

Notes are never exported (D-66), so they are not in a sidecar. photoRx's namespace
is `https://github.com/philcifone/photorx/xmp/1.0/`. Every sidecar carries
`photorx:Version`, so the format can change without breaking old exports.
A sidecar is written only for a photo with something to say; one that has
nothing now loses its old sidecar in `<data>/xmp/`, which photoRx keeps
matching. Photos whose file is missing are skipped.

**Lists** (manifests; Export's List, D-71): the photos in view, in
their order, downloaded as CSV or JSON. Version 1's fields, in this order:

| Field | What |
|---|---|
| `path`, `name` | The file, relative to the library, and its name |
| `flag` | `pick`, `reject` or empty |
| `stars`, `color` | 0 to 5; red, yellow, green, blue, purple or empty |
| `title`, `caption`, `keywords` | As written; keywords with their levels (`travel/dc`) |
| `taken` | `YYYY-MM-DD HH:MM:SS`, the camera's local time |
| `camera`, `lens`, `shutter`, `aperture`, `iso`, `focal_mm` | From the file's header |
| `width`, `height` | In pixels, as shown (after the orientation) |
| `edited`, `missing` | `true` or `false` |

- JSON: `{"photorx_list": 1, "exported": "<UTC time>", "photos": [...]}`,
  one object per photo with the fields above, keywords as an array, an
  empty field as `null`.
- CSV: RFC 4180, UTF-8, a header row with the field names, keywords
  joined by `; `. A CSV has nowhere to carry a version, so its header is
  the contract: read columns by name; a later version only adds columns
  at the end, recorded here.
- Notes are never in a list (D-66).

**PDF, Pages** (Export's PDF): each photo a page, and each layout on the
strip, in the strip's order until moved up or down or taken out in the list
there. A photo is finished with its edit, in sRGB, a JPEG; its page is its own
size at 300 dpi, or Letter or A4 (standing, lying, or as the photo is), the
photo whole, centered, with no margin, made smaller to 300 dpi when it has
more. A layout's page is its own size, bleed included. `POST /api/book` takes
the pages (`{photo}` or `{layout}`, up to 200, 600 MB in all) and answers at once;
`GET /api/book/ID` says how many are done, then gives the download link;
`DELETE` stops it. The page writer is `pdf.rs`; a layout's own export uses it too.

**PDF, Contact sheet** (D-73): the grid's cells in
view (a stack once, by the photo on top), as a PDF written by photoRx
itself. Letter or A4, portrait or landscape, columns (1 to 12) and rows
(1 to 16) a page, the margin (0 to 2 inches, set in mm or inches), file
names under each photo (on or off), and a heading and a smaller
subheading on each page (either empty for none; they start as the
folder's name and the date), each in a font of its own (D-75); the page
number at the foot. The cell size follows from these and is shown while
choosing. Each photo is its grid thumbnail, edit included, embedded as it
is (a JPEG, its ICC profile kept); one that cannot be read is a gray box.
Names and page numbers are in Outfit. The fonts are embedded (only the
letters used), so the sheet looks the same anywhere and its text can be
searched and copied; a letter the font lacks prints as `?`. Helvetica,
when chosen, is the reader's own and covers Latin-1 only. Up to 2,000
photos a sheet.

### 9.1 Import from a card

`crates/photorx/src/import.rs`; the page's side is `lib/import.svelte.ts`.

- **Finding a card.** `lsblk`, asked with the page's poll: a removable drive
  (or a laptop's own card slot) with FAT or exFAT, which is what cameras write.
  A mounted one needs a `DCIM` folder. One not mounted is listed as found, and
  mounted only when opened, by `udisksctl`, read-only; with no `DCIM` it is
  unmounted again. Hard disks in USB cases do not call themselves removable, and
  are never offered. UDisks lets whoever is logged in at the computer mount a
  card; a server nobody is logged in on needs a polkit rule, or the card mounted
  some other way. On a Mac, cards are mounted by the system, under `/Volumes`.
- **Any signed-in device** may see a card and import from it.
- **Here already** is the relinking test: the same size, then the same
  fingerprint. A photo that was in the library and is gone says so, and is not
  chosen. An open card is compared again whenever the library changes; its
  own files' fingerprints are kept while it is in.
- **A copy:** read once, hashed (BLAKE3) as it is written under its hidden name,
  flushed, read back and hashed again; a mismatch gets one more try. A shot's
  files (RAW, JPEG, `.xmp`) are all checked before any is named, and share a
  number when a name is taken (`-2`). A file already there, byte for byte, is
  left and counted as there.
- **One import at a time,** on the server. It stops when asked, when the card
  goes, or when the disk is full, keeps what is done, and can carry on until
  photoRx restarts. 1 GB is kept free.
- **It goes ahead of any scan.** Its folders are in the index from the start,
  and the page goes to the first one; each photo is listed within about a
  second of being named, and one the library had and lost gets its decisions
  back. How it went is said at the end, at once if something failed, else when
  no photo is open.
- **The folder** is `DATE_NAME` in the folder used last (the `import_dir`
  setting, each library's own, relative to it). Change picks another inside the library,
  wherever the library is; the folder browser shows only it, and the desktop
  app's dialog opens there. It may exist already. The date is the
  day of the import, the first photo's, or none (the choice is remembered on
  the device), and can be typed over; either part may be empty, not both.
- **Splits** give one import several folders: a table, `SPLITS` in
  `lib/card.ts`, with a switch in the window for each that would make more
  than one. By month is the only one: `2026-06_NAME`. A shot's files stay
  together, in its earliest file's part. The window shows each part's first
  pictures (3 on a phone, 5 wider) and how many more there are; only those are
  read.
- **Photos already here** can be chosen by hand, under All, and copied again to
  another folder. In a folder that has the same file, they are left alone.

## 10. glitchRx: two apps in step

There is no handoff (D-65): each app opens only its own files. A photo
reaches glitchRx as an export from photoRx.

Keeping the apps in step (D-9): `CLAUDE.md`, "The family".

## 11. Plans and history

What comes next is in `ROADMAP.md`, what each release changed in
`CHANGELOG.md`, and the plans past phases and releases were built from in
`docs/archive/build-plans.md`.

## 12. Testing and quality

Gate: `just check` (`scripts/check.sh`; the steps are in `CLAUDE.md`).
Required tests:

- No write to the library: the test suite runs against a fixture library made
  read-only, and every operation must succeed.
- Reconcile: rename, move, delete, re-add, duplicate.
- RAF preview extraction on a small fixture; a truncated file fails cleanly.
- Auth: no token, wrong token, cookie, `?token=` redirect.

## 13. Out of scope for now

Cloud sync, face recognition, maps, AI tagging, video.

## 14. Open questions

In `STATUS.md`.

## 15. Edit mode (D-40, D-45)

### 15.1 What it is

Cull, then edit (D-40): a light, non-destructive photo editor inside
photoRx, professional in look (D-45), for the handful of adjustments most
photos need, raws developed from the sensor (15.9). Not layers, not a
second glitchRx. The library is never written (section
2); an edit is a list of **steps** replayed on the original.

### 15.2 Tools

| Tool | Source | What it does |
|---|---|---|
| Levels | glitchRx `levels` | Black and white points, midtone gamma, output black and white; all channels or one. |
| Curves | glitchRx `curves` | A tone curve through up to 16 points; all channels or one. |
| HSL | glitchRx `hsl` | Hue, saturation, lightness, by color range. |
| Color balance | glitchRx `balance` | Shadows, midtones, highlights pushed toward a color. |
| Invert | glitchRx `invert` | Seven ways, as GIMP has them: negative, linear, value, hue, saturation, lightness, solarize. glitchRx's eighth mode (samples) is a glitch and is not offered. |
| Exposure | photoRx `exposure` | Brightness in stops (EV), -5 to +5: +1 doubles the light, worked in linear light. |
| White balance | photoRx `whitebalance` | Temperature (blue to amber) and tint (green to magenta), -100 to +100: gains on red, green and blue in linear light, a gray keeping its brightness. |
| Hue EQ, Neutrals EQ | photoRx `hueeq`, `neutralseq` | D-67: Hue EQ's three curves and Neutrals EQ's two, each the Curves step's text (`IN:OUT/...`, 0 to 255), 128 no change. **Hue, Saturation, Brightness** run round the hue circle of OKLCh (0 to 255 once round, 0 degrees at both ends; the curve wraps, Steffen's tangents): up to 60 degrees of turn, twice the chroma or none, half the brightness again or half of it, each scaled by chroma (none below 0.002, full from 0.04), so grays never move. **Neutrals EQ** holds `temperature` and `tint`, along OKLab brightness from black to white (the Curves step's line), tinting grays toward amber (65 degrees) or blue, magenta (330) or green, up to 0.06 chroma, fading out as chroma reaches 0.1. Values read as sRGB; a color pushed past sRGB is clipped. Each a step with a tab per curve (option A), a wide editor, the photo's colors behind each curve (rx-develop's `spread`) and a pipette that puts a point where a color picked on the photo sits (rx-develop's `place`). |
| Channel mixer | photoRx `channelmixer` | Red, green and blue each made from a mix of all three, in linear light: nine shares, -150 to 150 percent, named by what is made and what goes in (`blue_green`), a tab per channel made. `grays`: `keep` (the default) makes up what a channel's shares lack of 100 with the pixel's own brightness (Rec. 709), so grays never move; `free` runs the shares alone. A color pushed past range is eased toward a gray of its own brightness, not clipped per channel. |
| Gray Mix | photoRx `graymix` | A color photo into gray. A pixel's light (Rec. 709 weights, linear) times 2 to the power of 2.5 x the curve `colors` at its hue (round OKLCh, wrapping, as Hue EQ's) x a weight for its chroma: x (3 - x^2) / 2 with x = (c - 0.002) / 0.15, at most 1, so grays never move. Seven dots that stay put (27, 62, 102, 142, 195, 253, 312 degrees). Untouched it still turns the photo gray, the one tool whose defaults change a picture. The filter and film keys (`lib/grays.ts`) only move the dots, to places worked out from Kodak's Wratten tables and the films' published sensitivities; IR is an imitation. |
| Print | photoRx `print` | A black and white print's contrast. A curve `zones` across eleven zones, 0 (black) to X (paper white), equal steps of CIE lightness, so V is middle gray (18% of the light): up or down moves a zone by at most 2. The dots stay put (15.6). Whole areas move together, on Zone EQ's edge-aware map (`zones::area_map`) measured in lightness, reach 0.033 of the long side, edge 0.07. Then `grade`, the paper's contrast, 0 to 5, 2 no change: how much harder each is comes from the ISO R ranges Ilford publishes for Multigrade IV RC (160, 130, 110, 90, 60, 40 for 0 to 5), even in the logarithm between. Above 2 a power S-curve about V, black and white kept; below 2 every tone drawn toward V, so black turns gray. Red, green and blue move by one factor: hue is kept and a gray stays gray. At grade alone each pixel is its own. |
| Toning | photoRx `toning` | A color for the shadows and one for the highlights: `shadow_hue`, `shadow_strength`, `highlight_hue`, `highlight_strength` (degrees round OKLCh; 100 is a chroma of 0.1), added in OKLab with its lightness kept. They cross by smoothstep along CIE lightness, moved by `balance` (-100 to 100, 0.4 of the range each way), and fade out below lightness 0.16 and above 0.86, so black and white stay clean. `paper` (`white`, `warm`, `cream`) multiplies linear light by the paper's color, b* 4 and 9 in CIE Lab. Each pixel is its own. The toner keys (`lib/toners.ts`) only set the four color sliders; their little prints repeat the engine's sums, and tests on both sides hold the same values. |
| Vibrance | photoRx `vibrance` | D-67: `vibrance` and `saturation`, -100 to 100, in OKLab, lightness and hue kept. **Saturation** multiplies every color's chroma by 1 + s (twice at 100, none at -100). **Vibrance** multiplies it by 1 + v x (1 - c / 0.2)^2 (up to twice for a near-gray, nothing from chroma 0.2), and, for plus, holds skin hues back (centered on OKLCh 60 degrees, 30 either side, smoothstep; 40% of the boost kept at the middle). A color pushed past range (below 0, or above 1 on a finished picture; before rx-raw's tone curve only below 0) is eased back along its own chroma (bisection) rather than clipped per channel, so hue holds. The Raw bar's Vibrance and Saturation are the same engine. |
| Dehaze | photoRx `dehaze` | D-67: `amount`, -100 to 100, the dark channel prior (He, Sun and Tang 2009), in linear light. Measured on a grid of the whole picture, at most 600 px on the long side (block means): the dark channel is each cell's lowest channel, eroded over a square of 0.02 of the long side; the haze's color is the mean of the top 0.1% of it; the haze map is 0.95 x the dark channel of the grid over that color, refined by a guided filter (reach 0.05 of the long side, edge 0.03) guided by brightness over the haze's color. Each pixel reads the filter's coefficients bilinearly from the grid and applies them to its own brightness, so the map follows edges at any size and previews, zoomed patches and exports agree. Plus: `(I - A) / max(1 - amount x haze, 0.1) + A`. Minus: a veil toward the haze's color, 0.2 to 0.6 of the way by the haze map, times the amount. The Raw bar's Dehaze is the same engine, its grid taken from the sensor through white balance, highlights and the color matrix. About 0.05 s on a preview. |
| Detail EQ | photoRx `detaileq` | Phil's "clarity" (D-67, option B, replacing the unshipped `localcontrast`): a curve `detail` across the size of detail, the largest at 0 (2^7 x `FINEST`, about a tenth of the long side) to the finest at 255 (`FINEST`, 0.0008 of it), evenly in doublings; 128 no change, the top 4 times the detail, the bottom none. The brightness is split by edge-avoiding à trous wavelets (5 x 5 B3 taps 2^j apart, each weighted `exp(-(difference / 0.05)^2)`), level j holding detail of 2^j to 2^(j+1) px; each level's gain is the curve's height at its size as a share of the long side (held past the ends), so previews match exports; levels past the curve's largest size or past the last moved are not computed. `midtones` (0 to 100) spares the darkest and brightest tones. The same change added to red, green and blue. About 0.06 s on a 2048 px preview and 0.7 s on 24 MP with every size moved (16 threads). |
| Sharpen and noise | photoRx `sharpen` | A guided filter evens out specks of color, brightness kept (`color_noise`, since 0.19.0: an older photoRx refuses a step that uses it), another smooths grain while sparing edges (`noise`), then an unsharp mask on brightness brings out detail (`sharpen`, `radius`). Set together, since each works against the other. |
| Collage | glitchRx's `collage` | Pieces of the photo, each cut out by an outline and drawn again as copies, which are moved, sized, turned or flipped; the original stays (below). |
| Text | glitchRx's `text` | Words on the photo, with a color and an opacity (below). |
| Shape | glitchRx's `shape` | A rectangle, an ellipse or a drawn loop on the photo, filled, with a border (below). |
| Straighten | photoRx `straighten` | A turn (`angle`, degrees): a homography, enlarged just enough to leave no empty corners, so the size stays (D-56). |
| Perspective | photoRx `perspective` | Tilts up or down (`vertical`) and sideways (`horizontal`), as if the camera had pointed differently: a homography, enlarged just enough to leave no empty corners, so the size stays (D-56). |
| Crop | glitchRx's `[crop]` | The part kept, as shares of the photo, framing the finished picture (`crop_result`, D-56). |

The first five are glitchRx's Adjust group and its invert, used as they
are (D-45). Every step has an opacity (D-47) and masks (D-64): glitchRx's
mask engine in `glitchrx-core` and the shared mask tools in `rx-ui`, so the
two apps mask the same way.

**Working on a mask** takes the steps' place in the panel (rx-ui's
`MaskScreen`), and ends on Done, folding the step, Edit mode, Crop, Raw or
Retouch, its work kept; zooming, comparing and undo do not end it
(`leaveFor` in the store: one function for every mode). The page draws the
mask itself with the engine's math (rx-ui's `maskdraw`, held to values the
engine wrote), so a stroke shows as it renders. Each part paints in, paints
out or intersects; the first says whether the mask starts from nothing or
from everything. The setlist holds that as `invert` and modes (rx-ui's
`kindOf`, `fromPlain`). With the mask hidden, a finger held still shows the
original, and one that moves or lifts paints. photoRx crops after its steps, so a feather reaches past
the crop to the photo's edge. Dragged points, corners and shapes stop at the
photo's edge; curve handles may pass it.

**What a mask is made of.** Drawn: a brush, a loop (a freehand outline kept as a
pen path), a pen path, a linear gradient, an ellipse and a rectangle. Found in
the picture: a color range (up to six pins, each a color with a hue and a
grayness it reaches to) and a brightness range. Used from elsewhere: a Collage
piece (its copies, where it was, or both) and a mask from Masks. The page reads
colors and brightness from a preview at most 1000 px long, of the whole photo,
as it reaches the step or as the original (`maskPictures` in the store). Fine
noise averages out at that size, so on a noisy, nearly gray photo a color
range's overlay can differ from the render by some percent of the area; the
render is what counts. A brush's strokes have a flow. With **Pen pressure** on
in Settings, a brush also asks what pressing harder does: more flow, a bigger
brush, or both.

**Grow.** A part's `grow` moves its edge out or in, before Refine and the
feather.

**Masks.** Every mask is one of the setlist's named masks (`masks`), whoever
asked for it; a step or a group has one part that uses it (`shape = "mask"`), so
a change shows wherever it is used. One made from a card is named after its step
or group, one made in Masks is "Mask", and a number tells two of a name apart.
A duplicated step shares its mask. A step's own mask, from an older edit, joins
the list when it is opened, not before. A color or brightness part reads the
original photo (`original = true`) or the picture as it arrives at each step that
uses the mask; a Collage's outline always reads the original. Edits the page saved
before this (`lists_version` under 17 in their state) read the original in the list.

The Masks card lies above the Steps bar, the masks in use first, then the
newest. The mask key in Canvas shows and hides it (kept on the device); on a photo
with no mask it is hidden until that key is pressed, and the first mask brings it
out. Its thumbnails need the original photo, so a raw that is not developed yet
is developed for them once it has been looked at for a moment.

A mask is opened under the id `listed:` and its number, which the store keeps
right when the list is renumbered, along with the step it was opened from; Done
goes back to where that was. The screen says what the mask is on. A new name for
a mask on several steps, typed from one of them, asks: rename it on all of them, or
save a new mask for that step alone. The new one takes what was changed since the
mask was opened (or last renamed), and the one the others use is again as it was
then. Leaving in the middle renames it and keeps the changes everywhere. A step's
trash can asks too: Take off leaves the mask in Masks, Delete mask is there only
when nothing else uses it. One in use cannot be removed from the list; emptied while
several steps use it, it shows nowhere, never everywhere. One never drawn goes when
it is left.

**Refine.** A part's `refine` (0 to 0.06, a share of the longer side) settles it
onto the original photo's edges, looking that far around; the engine does it,
before the feather. On the page a part is drawn plain while a finger changes it;
when the change is done, the server's mask view of that part alone (`refreshEdges`,
rx-ui's `maskEdges`) takes its place. Those are the preview's size, so zoomed in
the overlay is a little softer than the picture.

**Collage.** A step holds any number of pieces: `pieces`, their numbers in the
setlist's `pieces`, from 1. A piece is an outline (one of the setlist's named
`masks`), a center and copies. All of a step's copies lie in one pile: `order`
lists them, the bottom one first, as `[piece, copy]`; one it leaves out goes on
top, and it is not kept while they lie piece by piece. Every copy is taken from
the picture as it arrives at the step, never from another copy.

It is worked on in its card (rx-ui's `CollageCard`, and `CollageStage` on the
photo), by two keys of which one or neither is on; only a press changes that, and a new
step opens with neither. The copies' tiles are there from the start, and one
tapped starts Move with it. The pieces' pictures load as the card opens.
**Cuts:** a tile for each piece, and a key beside them that opens the tools for
another (open while there is none). Each shape chosen there is a new piece, with
the mask tools unchanged (the outline's id is `outline:`, its place in the step
and the step's id); parts can be added to a piece, and copied mask parts pasted
as one. The copies are left out of the picture meanwhile, and the other pieces
are dashed outlines.
Brightness reads the original photo, as the engine's does. A piece nothing was
drawn in is dropped. A new piece has one copy, in place. **Move:** its key
comes once something is cut. One finger on a copy, or two on the one in
hand; a drag out of an outline makes another copy; the card has a tile for each
copy, dragged into another order, and Another copy, Flip and Remove. Beside the
copies the photo pans, zooms and shows the original as ever. Nothing but
outlines and handles lies on the photo. The card has opacity and no Add mask (a
mask the step already has can be edited).

A copy being dragged is drawn by the page, on top and without the steps after
it, over a picture rendered without it, until the picture with it arrives.
`POST /api/photos/{id}/cutout` (`{recipe, step, piece}`, the piece by its number
in the setlist) gives a piece as the picture reaches the step: a PNG, its place
on the whole photo in `x-place`, or 204 while its outline is empty. The center
is the piece's middle: when a new outline moves it, the copies stay where they
lie. Duplicating the step makes other pieces on the same outlines. A piece goes
with its last copy or its step, unless a mask names it. Taken out in the card,
its outline goes too when nothing else uses it; when the step is deleted, a
drawn outline stays in `masks` (rx-ui's `lists`, which renumbers what is left).

**Text and the canvas** are glitchRx's (its SPEC 8.8 has the format, the fonts,
the canvas's sizes and its one list of layers), drawn by glitchrx-core: the Text and Shape steps, a mask's
Letters, and the canvas the finished picture lies on (`[paper]`), set in the
crop screen's third tab. What is photoRx's own:

- The canvas goes on last, after the tilts and the crop. Previews never have it:
  the page draws it, and `RecipeDto` carries it only to be saved or exported. A
  zoomed part asked for with a canvas has it. Thumbnails of edits have it.
- An open Text card's words can be moved on the photo; a tilted photo shows level
  meanwhile, as for a mask.
- A quarter turn, in the crop screen or from the grid, leaves the canvas as it is
  and keeps words upright, their box's middle where the turn takes it.
- Looks leave a Text or Shape step out, as they do Retouch, Collage and Lens; the canvas is
  not part of one.
- The canvas's unit is a setting, `paper_unit` (`in` or `cm`).
- JPEG, PNG and TIFF exports say the canvas's dpi.
- An export's own size (`print`, glitchRx SPEC 8.8) goes for that file alone; the
  `written` table records it, so Save over repeats it. A `.phrx` never has it.

A preview, zoomed part or mask whose request is dropped stops rendering at
its next step (`edit::stop`), and the steps already run stay kept.

### 15.3 Where an edit lives (D-45)

- **In the data folder,** as a Lightroom catalog keeps its edits: a table
  `edits` (owner, photo id, the setlist as TOML, the editor's own list as
  JSON, when changed), keyed by photo id like decisions: a moved file
  keeps its row (D-11), so it keeps its edit. The setlist holds the steps
  that render (switched-on ones); the editor's list also keeps steps
  switched off, their names and grouping, and comes back as it was left.
  Schema version 5. API in glitchRx's JSON shapes (D-50): `GET`, `PUT`
  (`{recipe, state}`; the recipe is checked and written as a setlist
  before anything is saved; no steps and no list removes the edit) and
  `DELETE /api/photos/{id}/edit`; `POST /api/photos/{id}/preview` renders
  an unsaved recipe on the cached preview (or the original), for the live
  view (its headers give the sizes, the render time and `x-icc`, whether
  the photo carries a color profile); `POST /api/photos/{id}/histogram` counts the picture reaching a
  step, for levels and curves (with `colors`, also the photo's colors as
  Hue EQ and Neutrals EQ weigh them, D-67); `POST /api/photos/{id}/color`
  reads the color reaching a step at a spot on the picture as shown, for
  their picker; `GET /api/effects` lists the tools as
  glitchRx lists its effects. The photo lists carry `edited` (when the
  edit changed), which the page adds to thumbnail URLs. Undo for edits as
  for decisions: in memory, per visit. An edit the server cannot read (a
  setting this build does not know) is never saved over: the editor says
  so, shows "Not saved", and keeps the stored edit as it was; its
  thumbnail falls back to the photo as it is, uncached. The same for an
  edit with a step this build does not have.
- **An edit is replaced only by someone who has read it.** `PUT` carries
  `base` and `DELETE` `?base=`: the `updated_at` of the edit being
  replaced, none for a photo that had no edit. If the photo's edit is
  another by now, the server answers 409 and writes nothing; the editor
  shows "Not saved" and says the edit was changed elsewhere. The same edit
  sent again (its answer was lost) is accepted and keeps its stamp.
- **A change is held until the server has it** (`saves.ts`): saves of one
  photo go in order, one that does not get through is tried again, also
  after moving to another photo, and opening that photo again meanwhile
  shows the held edit. Leaving the page saves at once; a page still holding
  an edit asks before it closes, where the browser allows it.
- **A `.phrx`** is the portable form: saving or sharing an edit, archiving
  and backing it up, moving work between the server and a desktop app.
  It holds the original and the steps, and needs no library. The file is
  the work: changes not saved to it are held in the database, as a photo's
  edit is, until the file is another version than the one photoRx last read
  or wrote. Then they are dropped and the file's own steps open, in the
  library or outside it; so too when it is saved over from another photo's
  edit (the raw it was made of). A new file time alone is no new version. Files are
  told apart by path, never by name.
- **Exports** render the edit into a new file in the export folder (or a
  download, or the phone's share sheet), never over anything but
  photoRx's own unchanged exports (D-54).
- Thumbnails and the photo view show the edited photo; the cache key adds
  a hash of the setlist, so an edit changes its thumbnail at once.

### 15.4 The engine

- `glitchrx-core`, from the public glitchRx repository, pinned to a tag
  (D-45), as a Cargo git dependency; a local path override while both
  change together. glitchRx's own code is not changed during this work.
- glitchRx's reader refuses a setlist with an effect it does not know, so
  photoRx reads the setlist itself (`edit/steps.rs`): its own steps
  (marked `owner = "photorx"`) are taken out, the rest read by glitchRx's
  own reader, and the two kinds run in the setlist's order on the same
  raster: glitchRx's in `glitchrx-core`, photoRx's in `rx-develop` (D-55),
  each blended at its opacity.
- Tools that reach across pixels (sharpening, noise) are set in the
  photo's own pixels. A preview or thumbnail is smaller than the photo,
  so it renders at the photo's scale (glitchRx's `Units`, the full size
  beside the canvas): the photo's long edge comes from the index.
- The raster is glitchRx's: 8-bit RGB, upright, its color profile kept
  aside and written into exports. Edited photos are decoded with
  `glitchrx-core`'s decoder, so a setlist renders the same in both apps
  (glitchRx's determinism rules, its SPEC 3.3).
- **Previews** come at the photo view's size while sliders move. The steps
  run on a picture about twice that size (512 to 2048 px, in steps of 128),
  so a phone's cost less. Once changes stop, the preview comes again at the
  screen's own pixels; only where 2048 px is still too few (a large screen, a
  tight crop) does a patch at full size follow. The full size otherwise
  renders for export and for zoom.
- **A change runs only the steps from it on** (`edit::kept`): at preview
  size, the picture the steps start from and those after the steps worth
  keeping are held in memory, 256 MB at most. The result is byte for byte a
  render from scratch.
- **Zoomed in, only the part on screen runs** (`edit::part`), with the same
  pixels as the whole render there. A step says how far past the part it
  reads: not at all, a margin, or wherever a copy or the frame takes it from.
  Masks and blending groups are drawn for the part too. Only Zone EQ, Print's
  zones, Dehaze and glitchRx's glitch steps need the whole photo; the steps up to the last
  of those run on it once, and that picture is kept. The part after each
  slow step is kept as well (`edit::parts`, 192 MB at most), so a slider
  reruns only what is below it.
- **The original photo, for masks that read it** (Refine, a Collage's
  outlines, and Brightness and Color with `original = true`), is what the first step gets, at
  the size being rendered. Under a one-way smush it is the smush's picture.
- **Named masks and pieces** (`[[mask]]`, `[[piece]]`, glitchRx's SPEC 8.7)
  are looked up before a step runs, for photoRx's steps as for glitchRx's.
  What is kept of a render counts them by what they are, not their number.
- Pictures of different sizes sit in exactly the same place
  (`media::shrink_exact`), so nothing shifts as one replaces another.
- A raw, or a 16-bit PNG or TIFF, is edited at 16 bits; TIFF and PNG
  exports keep them, JPEG, WebP and AVIF are 8 bits.

### 15.5 The format

- One setlist format for both apps (D-27): glitchRx's TOML (`format = "glitchrx-setlist"`, version 10 in glitchRx 0.4.2; it reads `[[step]]` and the older `[[jam]]` alike), with
  photoRx's steps among its steps. One that uses named masks, pieces or the
  mask parts that came with them is version 15, and one with a named mask that
  reads the picture at its step is version 17; one with a text or a canvas is
  version 18. A `.phrx` keeps its own version: the setlist inside says what it needs. Before 17, a named mask's Brightness
  and Color parts are read as `original`. glitchRx writes them `[[jam]]` (and
  reads the older `[[step]]`); photoRx writes through glitchRx's own
  writer (`Recipe::to_toml`), so its files are exactly glitchRx's.
- Each photoRx step carries `owner = "photorx"`, so a later glitchRx can
  show it locked ("only editable in photoRx") without knowing the tool,
  and photoRx shows glitch steps locked the same way. The crop is glitchRx's
  recipe-wide `[crop]` with `crop_result = true`; the turn and tilts are
  photoRx's `[frame]` beside it (D-59). glitchRx 0.11.0 reads `[frame]
  turns` itself but refuses tilts, so photoRx takes its `[frame]` out
  before glitchRx's reader sees the setlist, and puts it back after
  glitchRx's writer.
- **`.phrx` and `.glrx` are one container** (D-45): the same zip and
  entries (glitchRx SPEC 8.1), with `mimetype` `application/vnd.photorx.project`
  and `format = "photorx-project"` in `project.toml`. Each app reads both
  and writes its own. glitchRx removes the location from the original
  inside; photoRx keeps it (D-60). photoRx's may hold a RAF original (D-57).
- A `.phrx` opens only in photoRx, and a `.glrx` is edited only in
  glitchRx (D-65); photoRx shows `.glrx` files in the grid as pictures. The
  server refuses to save or export an edit of one (403); an edit from before
  that can still be removed. In the app the Edit key looks off for one and a
  press says why, the edit strip leaves them out, and Edit or Turn on a
  selection does the others and says how many were left out.
- **A `.snrx` is scanRx's** (its SPEC 6.1): one film frame in the same
  container, `mimetype` `application/vnd.scanrx.project`, `format =
  "scanrx-project"`, version 1 (a newer one is refused). photoRx reads
  `project.toml`, `conversion.toml`, `positive.tif` and `preview.jpg` by
  name, each capped (the TIFF at 4 GB, the TOML at 1 MB, the preview at
  8 MB); `negative.tif` is never read, and a `.snrx` is never written.
  - The grid and loupe show `preview.jpg`. The size is the positive's,
    read from its header inside the zip.
  - Edit starts from `positive.tif` (16-bit sRGB, edited at 16 bits like
    any 16-bit TIFF), with no steps. It saves like any photo; as a
    project, the positive is the original, named for the frame
    (`NAME.tif`).
  - The info panel shows the frame's facts from `conversion.toml`,
    read-only: the scan (dpi, the frame's size as it stands) or the file it
    was made from, the film, the conversion's settings, the scanRx that
    wrote it. Converting again is scanRx's.
- **A project holds originals up to 1 GB** (glitchRx's cap, which
  photoRx's reader keeps). Saving a project from a larger photo (a 4x5
  scan's positive is about 1.2 GB) is refused before any work, with the
  photo's size; it saves as a picture instead.

### 15.6 The GUI

- **The mode switch** (D-49): the green tab is Edit, and Export moves to
  the filter rows; in edit mode the green tab is Export (Done, a check, while a mask is
  worked on, with a key to hold for the original beside undo) and the back
  chevron leaves. **Layout**: glitchRx's: the
  photo, the steps column beside it, a strip of the folder's photos
  below; on a phone the photo above, the steps in a sheet. Tools are added
  from the add tab on the right edge, on both (the desktop rail is gone in
  both apps): away while cropping or in full view, and on a desktop it comes out when the mouse rests on the edge, goes
  back a moment after it leaves, and its tools row stays over the panel.
- **glitchRx's editor, copied** (D-50): its step cards (numbered, the
  on/off key, its LED lit while the step is on, fold, More info, move, duplicate, remove), its controls
  (sliders on one line, levels with its histogram and handles,
  curves with channel tabs and histogram, HSL's color dots; the tabs keep
  their own settings, 15.11), list editing
  (hold a card: select several, drag to reorder, rename, duplicate,
  remove), the add tab at the edge (its tools by what they are for: Black &
  White, Light, Color, EQ, Fix and Effects, a display matter: `palette.ts`; then
  Looks, below), and on a phone the steps as a bottom
  sheet with a grabber. Undo and Redo sit in the top bar; the original
  shows while the photo, or \, is held. Steps of tools
  photoRx does not offer are left out of the list (each app edits only
  its own files, D-65).
- **The histogram** is of the picture on screen, counted in the page from its
  own pixels (`editor/lib/counts.ts`), so it costs the server nothing. On a
  phone it lies behind the photo count, always; on a desktop it is on top of
  the panel, folded away per device. Its lights mark what is clipped (any
  channel at its end, or all three black) over the photo and its sharp part.
- **Common tools go without words:** no line beside their settings and no
  More info (the list: `web/src/editor/lib/plain.ts`). The line still shows
  on hovering a setting's name.
- **A deleted step slips away** to the left and fades while the list closes its
  gap, in one movement (`rx-ui/closegap`). The step itself is gone at once.
  Nothing moves with reduced motion.
- **Step numbers:** a new step takes the number after the highest its kind
  has, counting steps kept in a smush. Two with the same number, in edits
  saved before that, are told apart when the edit opens.
- **The bottom bar**, in glitchRx's order: the photo's name, its size (and
  the picture's after a crop), the format, 16-bit, turned upright, ICC and
  the file's size, and a raw's settings in a few words; the render time,
  exact (the sharp patch of the newest change) or approximate (the preview
  picture's); Saved or Saving; the version tag at the right end. A chevron
  stands at the left end. A phone keeps the name, format, file size, Saved and the chevron. A
  name too long is shortened in its middle: its last 14 characters always
  show. "Not saved" stands there while changes are not being kept, and a tap says why.
- **The bar opens** by the chevron, a tap on it, or I, to the info panel
  (`ExifPanel`: title, caption, keywords and notes to edit,
  then the file's details), with the crop's size, the render time and the
  version added. Notes written there are the photo's notes. It is a drawer
  whose front is the bar's own line: the line rides up with
  the name and the chevron, which flips on the way, and draws the details up
  behind it. On a phone it takes exactly the steps' room, so the photo does not
  move, and passes over the steps and the add tab, which stay as they were. On a
  desktop it is as wide as the window, the details in columns, and the photo and
  the steps move up to stay clear of it, still in use; the add tab stays where it
  is, underneath. Its line is dragged to set the height (two fifths of the room at
  first; at least 116 px, and 240 left above it), or the grip takes the up and
  down keys; the share is kept on the device, and dragged to the foot it closes.
  It has the bar's surface and square corners, so it does
  not read as the steps' panel. It stays open from photo to photo. Escape closes it, and
  so do full view and cropping. On a phone it stands as tall as the expanded
  steps while a text field has the cursor, clear of the keyboard. photoRx
  only: glitchRx edits no metadata.
- **The add tab's room:** the steps narrow for the tab while it is out. The
  cards above them (Canvas, Raw) stand above it and keep their width. As the
  panel is dragged down, the tab leaves when it comes within 24 px of them.
  Where a short screen rests the panel closer than that, the tab stays, and
  those cards narrow only if more than its thin tip is beside them.
- **Arrow keys on a slider:** left and right step the slider under the mouse by
  one value, ten with Shift; anywhere else they go to the next photo. In the
  crop screen, too, they step the slider under the mouse or last clicked.
- **The magnifier** (`rx-ui`'s `Magnifier`), for a finger or a pen on fine work:
  a small brush, a mask's handle or point, a loop, the crop frame's corners and
  edges, Draw lines, and Retouch's spots. A round lens in a top corner of the
  stage, which changes corner when the finger comes near, shows 2.2 times what
  lies under what is being placed (the handle itself, not the fingertip), with
  its lines but not its handles. Not while a whole shape or the frame moves, nor
  under a mouse, which covers nothing. On unless switched off in Settings, per
  device.
- **The lens on the photo** (`Lens.svelte`): hold the Canvas zoom key, and a
  round lens stands on the photo, showing what is under it at 100% (twice the
  view once that is there), from the same full-resolution parts a zoomed view
  asks for. It is dragged, or moved with the arrow keys, and stays where it is
  left, in shares of the picture, from photo to photo; a tap on the key or
  Escape puts it away. Holding the photo shows the original in it too. It steps
  aside while masks, spots, a Collage's pieces or the pipette have the fingers.
- **Retouch** has round spots, which Heal or Clone, and brush strokes, which
  only clone: heal's math is for circles. Both are entries of the step's `spots`
  text, in the order they are applied, joined by `; `. Positions are shares of
  the photo's width and height, `r` a share of its long edge:
  - `h` or `c`, then `x y r sx sy`, then `feather opacity` when not the defaults;
  - `b x y r sx sy feather opacity x1 y1 ...`, a stroke: always all seven, then
    its points after the first, up to 512 in all. Every point copies from the
    same distance away, `(sx - x, sy - y)`, out of the picture as it was before
    the stroke.

  A version from before strokes refuses a step that has one, and says so; it
  never drops it. With the brush in hand a drag paints over anything but the
  picked stroke, which it moves; a tap picks one, or puts the pick away. The
  server picks a new one's source: the place nearby that looks like what is on
  both sides of the stroke, so not another piece of the same wire.
- **The save format** is a setting (`save_format` in `config.toml`), the same on
  every device and blank until chosen. While it is, Export saves nothing; the
  first format picked on the sheet becomes the setting. After that the sheet
  opens on it whatever was saved last, and another picked there is for that time
  only. Save over keeps the format of the file it writes. Each format's own
  settings (quality and so on) stay with the browser.
- **The pipette** (Raw's gray point; Hue EQ, Neutrals EQ and Zone EQ) has the
  same lens at 7 times, the pixel outlined and its color round the rim. A finger
  slides on the photo and lets go to pick; under a mouse the lens stays beside
  the pointer and a click picks. Two fingers still zoom, and pick nothing. By
  keyboard: arrows, Shift for ten, Enter, Escape.
- **Color tools on a black and white** (`lib/gray.ts`): White balance, Vibrance,
  HSL, Channel mixer and Hue EQ change how each color comes out in gray only above
  the step that takes the color out (Gray Mix, or Vibrance's or HSL's saturation at -100, at
  full opacity and unmasked, in no group that is either). A new one goes in at
  the end like any other, and no tool is hidden on a gray photo. A step may sit
  anywhere; one that does nothing where it
  is has a key on its card, "Move above b&w step", gone once it has moved. Which
  ones do nothing is followed step by step: Vibrance, Hue EQ, HSL with its overall
  Lightness at 0 and the Channel mixer on Keep grays, while a step above has left the
  photo gray. Toning, a color channel's curve or any tint brings color back, and a
  group at part strength or masked lets the color through. No key where there is no
  simple place above: in another group, or below smushed steps, or on a photo that
  is black and white to begin with.
- **Dots that stay put** (`lib/dots.ts`, a mode of `CurveField`): a curve whose
  dots have fixed places across and go up and down only. A tap beside one sends
  the nearest there, a double tap puts one back, and within 5 of no change a dot
  settles on it. The setting is ordinary curve text, and a curve with other dots
  is read where these are. Its pipette works by dragging: press the photo, and
  the nearest dot to that spot follows the finger up and down, one entry in the
  history for each drag, until the pipette is put away.
- **Moving between photos:** the arrows sit at the
  ends of the strip, off the photo; on a phone, a row under the photo with
  the arrows and the photo's place ("5 of 860").
- **Geometry tools** (D-56, D-58): Crop in the Canvas card opens the crop
  screen (`rx-ui`'s `CropScreen`), whose modes are Crop, Straighten and
  Perspective, with sliders. The page tilts the picture itself, so a slider
  asks the server for nothing. The turn and tilts are the edit's frame, not steps (D-59). The
  Crop key's icon is lit while the photo is cropped, turned, straightened or
  tilted, and the crop screen's Reset clears all four from any mode. The zoom
  key's is lit while zoomed in (by the key, a double tap or a pinch), Collapse
  all's while every step is folded, and the Edit key's in Edit mode, which it
  also ends. The frame is kept on
  the photo's whole pixels as it is dragged, a ratio to within half a
  pixel, and Original is the whole photo. On a phone the crop screen takes
  the whole screen, over the top bar and the status line, which comes back
  only for an error.
- **A picture keeps the shape it was rendered for** until the render of a
  new crop, turn or frame replaces it, and is never stretched into the new
  one. After Crop, the stage shows the crop screen's own picture, cut and
  moved by the page, until that render comes. The crop screen opens the same
  way: on the picture the stage was showing, in its own shape, until its own
  is rendered. The size in pixels appears once the photo's is known. Both
  start from the grid's small picture until the preview has downloaded. The
  working line runs until the render replaces it: on a phone along the top of
  the screen, as the crop screen covers the top bar.
- **Nothing is saved until the photo's saved edit has been read**, and Crop
  waits for it. An edit that cannot be read, or whose tools' list did not
  load, is never saved over.
- **Quarter turns:** Crop mode has Turn left and Turn right (Lucide
  `rotate-ccw`, `rotate-cw`), kept in the frame as `turns` (0 to 3,
  clockwise). Unlike the angle and tilts, they say which way up the
  photo is, as an orientation tag does, so they apply first, as the photo
  is read: every step, mask, spot, the sliders and the crop work on the
  photo the right way up. A turn moves the crop, every mask, Retouch's
  spots and the tilts with the photo, so each still covers what it did;
  like the sliders it is one undo step with Crop, and Cancel puts it back.
  The original (hold to compare) stands the same way up. While steps are
  smushed, the frame records the turn the smushed picture was made at
  (`[frame] smush_turns`, left out when the same as `turns`) and the
  server turns the picture by the difference as it reads it, a one-way
  smush's included; the smushed steps keep their masks as made and turn
  with Unsmush. Made again from its steps (after a
  restart), the picture is the same for every step photoRx offers, none
  of which works in one direction only.

### 15.7 Export

glitchRx's export (D-53): the green tab in edit mode opens its window. X at the
left, and one green key, **Save**, at the right. Under them:

- **Save & Overwrite?**, a card, once the photo's edit was saved on the server: the
  same file again, in the same format and settings, with the steps as they are now.
- **The file:** its name (suggested: the one the photo's edit was last exported under,
  else `NAME-edit`), its format (a project, TIFF, PNG, JPEG, WebP, AVIF, or DNG, D-63)
  with that format's settings, remembered per browser; its size; Include location.
- **Save to:** this device, or the server, remembered per browser. The server's is the
  export folder in Settings, or one chosen in the folder picker, with the setlist
  beside it if asked. In the desktop app they are Downloads and a folder.
- **Dupe and setlist,** a row that opens: create a dupe, load or download a setlist.

**Size** (`rx-ui`'s `exportsize.ts`) is for that file alone: full; 4K, Web or Small by the
longer side; a print from 4 x 6 to 16 x 20 in or A5 to A3; or your own: pixels it
fits in, with either side left free, a percentage, or a print size. Nothing is cropped
or enlarged. The numbers typed are remembered on the device; the size is full again.

The edit renders on the photo decoded at full size; the breadcrumbs' row says "step 2
of 3", then "encoding", with an X that stops it. On a phone the finished file waits on a card
for a tap: the share sheet, or over plain HTTP the save viewer
(press and hold to save to Photos). A taken name asks Keep both,
Replace or Cancel, and files are claimed with
`create_new`. Replace, and Save & Overwrite?,
write only over files photoRx exported itself and that are unchanged
since (D-54): a `written` table records each file saved (path, photo,
format and settings, size, modified time). A replaced file is written
beside it under a hidden name, then renamed over it in one step. Save
next to original stays out: your photos' folders are written only when
you choose one. Routes: `POST /api/photos/{id}/export` (a download link),
`/save-to`, `/suggest`, `GET /last-save`, `POST /save-over`; `GET /api/exports/{job}` and `POST .../cancel`;
`/api/downloads` (links need no token: the 128-bit id is the secret);
`/api/recipe/to-toml` and `/from-toml`;
`GET /api/looks`, `PUT` (`{opacity, steps, replace}`, 409 when the name is taken)
and `DELETE /api/looks/{name}`.

**Project** (D-57): one of the formats. It is a `.phrx` (15.5) and saves like a picture, by Download or
into a folder, as the export format `phrx`; its progress reads "Packing
the project". JPEG, PNG, TIFF and RAF photos.

### 15.9 RAW and DNG (D-60 to D-63)

RAF (X-Trans included), CR2 and DNG are developed from the sensor's data
at 16 bits by `crates/rx-raw` (its README), shared with glitchRx; the
Raw card sets what belongs before the steps. It opens the Raw toolbox in the
steps' place. The panel's top row stays: its Raw toolbox key reads Done and goes
back to the steps, and the Canvas keys work as before, the magnifier included.
Crop opened from there comes back there. Under the row, five cards scroll: White balance (with the gray-point picker),
Light, Curves, Color, and Detail (with Dehaze, Rebuild highlights and Show
clipped). Each folds to a line saying what it changed, Curves to its curve in
small; which are open is remembered on the device. Reset is under the last.
DNG is also an export
format, written into the export folder, never over the original: a raw
left as it is goes out as its sensor data, lossless; an edit goes out
finished, as a 16-bit linear DNG.

**A raw keeps the look it was edited with.** `[develop]` records the version of
the developing, which decides the default look: 1 and 2 share the first, 3 has
a softer, deeper black, more contrast, and darks that keep their color, and 4
adds color noise cleaned at 25. That one is written as set, a 0 included, and
left out at 25; a DNG photoRx wrote finished has none by default. A new
edit of a raw records the current version from its first change, even with
nothing else set. An edit that does not say, with no table or from an older
page, is version 2, for ever: raising that would change every old edit. Reset in
the Raw toolbox, a loaded setlist without raw settings, and the original shown
by press and hold all keep the edit's version. With no edit, or one taken back
to the original, a raw is developed as today.

### 15.10 Groups and smush (from glitchRx 0.10.0)

- **Dragging in Edit mode** (rx-ui's `dragrows`): a finger holds a row 0.2 s
  and it lifts; moving before that scrolls the list, from the grip too. A mouse
  drags from anywhere on the row. A copy of the row follows, the gap shows
  where it would land, and the photo follows too. Between rows it reorders.
  Resting 0.4 s on the middle of a step lights it ("Group with Curves"), and
  letting go groups the two; on a group's header, or between its steps, it
  goes in, and past its edge it comes out. A group left empty goes, with its
  mask and opacity. A group moves whole; a setlist's takes no step in and lets
  none out. Letting go is one undo step; Escape puts everything back, and no
  other key acts meanwhile.
- **Holding a step's card, or a group,** by its header 0.3 s opens Edit mode with that step
  already lifted, under the same finger. Let go without moving, it is selected.
- **Groups**: glitchRx's `[[group]]` in the setlist; a step names its
  group by number (`group = 1`). A group has a name, an opacity and a
  mask, blending its steps as one with what came before; a group
  switched off leaves its steps out. Edit mode's Group and
  Ungroup; the stack shows a group as a tray sunk in the list, its cards in it, and
  its own opacity and mask on one line above them.
  The panel, that section and edit mode's bar are `rx-ui`'s, shared with
  glitchRx; the bar fits any panel from 288 px. The
  mask view and step pictures (`step`, or `group` in
  `POST /api/photos/{id}/mask`) see groups as the render does.
- **Looks** (`looks.ts`): the add tab's last group. Its row shows the open photo
  in each look, by kind, the user's own first, and nothing
  dims the photo behind it. Held, a look shows on the photo until let go, small at
  first and then sharp, and the edit is not touched; a tap adds it and closes the
  add tab. A look goes in as ordinary steps in a group named after it,
  after every other step; its strength is the group's opacity. Looks stack, each
  with its own strength and mask, so two can go on two parts of a photo; the row's
  pictures show each over what the photo has. Those on are ringed, until their
  group is renamed. The editor's list marks the group (`look`); a `.phrx`, which
  has only the name, is known by the names of photoRx's own. Nothing in a saved
  edit is new: a look changed or removed later changes no photo.
  - **photoRx's own** are `web/src/editor/lib/looks.json`: a new one is an entry
    there, no code. None sets white balance, exposure, levels or dehaze, and only
    Hard Print has grain (tests hold the first).
  - **The user's**: *Save as a look* on any group's panel; the group takes the
    look's name. Kept as a recipe in `<data>/looks/NAME.toml`, one group with its
    opacity. Left out, and said so: masks, and steps made for one photo
    (Retouch, Collage, Text, Lens); steps switched off too. A name of photoRx's own is
    refused; one of the user's asks before it is replaced (case does not tell
    two names apart). The row's Edit key removes them. A file this version cannot
    use is listed, disabled, with the reason. The daily database copies do not
    hold them.
- **Smush**: `[smush]` in the setlist (`picture`, `count`, and the kept
  steps as `[[smush.jam]]`, photoRx's among them). `POST
  /api/photos/{id}/smush` (`{recipe, through}`) renders the first
  `through` steps that run at full size: on the canvas, with the raw
  settings, before the frame and the crop of the result. The steps below
  start from that picture, scaled for previews. While smushed the raw
  settings are fixed; crop and frame are not. The Raw card's key shows a lock
  and "Smushed"; a tap offers Unsmush there for a few seconds.
- **The smushed picture is disposable** (the cache invariant): held in
  memory, a few at a time, by fingerprint. The photo's saved edit always
  keeps the smushed steps, and when the picture is not held the render
  runs them instead, to the same picture. Exports are byte-identical
  either way. On its first render the editor asks whether the picture is
  held (`GET /api/smush/{picture}`) and, if not (a restart), makes it
  again from the kept steps, as glitchRx does.
- **A `.phrx` with a smush** carries `smushed.png` (project version 3;
  without a smush, a project is still written at version 1 or 2). Keep
  the smushed steps, in the save dialog's Project tab, decides whether
  the project's setlist keeps them; off, the project is one-way, and its
  edit reads the picture back from the project when it is opened.
- A setlist file loaded into a photo unsmushes: its kept steps come back
  as steps, and a one-way smush is dropped.

### 15.11 Tabs that keep their own settings (from glitchRx 0.11.0)

- Color balance (`balance`), Hue and saturation (`hsl`), Curves and
  Levels are at effect version 3, with one parameter per tab: the master
  tab's (RGB, All) under the plain names, the others' as `TAB_NAME`:
  `shadows_red` to `highlights_blue`; `hue`, `saturation`, `lightness`
  and `reds_hue` to `magentas_lightness`; `points` and `red_points` to
  `blue_points`; `black` to `out_white` and `red_black` to
  `blue_out_white`. Color balance has no master; its Keep luminosity is
  one switch for the step. `GET /api/effects` lists each effect's `tabs`
  (`names`, `master`, `params`, `multi`) and, on an upgrade, `into_tabs`
  (`by`, `default`).
- **Old edits keep their picture.** `glitchrx-core` upgrades an older
  step on reading (setlists, `.phrx`, the database): its values move into
  the tab its `tones`, `range` or `channel` named (`reds+blues` into
  each), and those parameters are gone. A setlist with a tabbed step is
  written as version 14. The editor's own list, kept beside the setlist,
  is upgraded the same way in the page (`lib/upgrade.ts`); its steps are
  saved with their effect version from 0.17.0, and an unversioned one of a
  tabbed effect is moved into its tabs, which leaves a current step as it
  is.
- **A setting with a slider** is one line everywhere, as in the Raw toolbox
  (rx-ui's `SliderRow`): its name, the slider and its value, dim while it is the
  default. Each card fits its longest name and the longest value its sliders can
  reach, and the sliders take the rest. The value can be typed, holding the name shows the default, and a
  setting that needs explaining (`plain.ts`) has a tiny (i) that shows it below.
- **The card** shows one tab's settings at a time (`TabbedFields`), with
  an accent dot on each tab that changes something. Hue and saturation's
  colors are a row of dots, All a rainbow first; several can be selected
  and are edited together, and a slider over different values reads
  "mixed", with each one's value behind its (i), until moved. Curves
  draws the other changed curves faintly behind the open one. The open
  tab is the card's, not the recipe's: a card opens on its first tab.
