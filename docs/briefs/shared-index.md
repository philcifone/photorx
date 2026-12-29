# Brief: a library inside a library shares its index (0.20.0)

Size: big feature: the backend, and a new page for adding a library. Hard to undo:
it moves decisions between databases and changes `config.toml` and the
schema. Not built. How it works is settled below; the page for adding a
library waits for Phil's picks (`docs/options/library/`).

**Problem.** `ALL UPLOADS` and `analog` are folders of `photography`, and
all three are libraries with a database each. A photo picked in one is
blank in the other, and photoRx reads the same files once per database.

**Moment of use.** Culling a shoot in `ALL UPLOADS`, then opening
`photography` to find the picks among everything else.

**Done looks like.** One set of marks, whichever library is open. Opening
an inner library needs no first scan. Someone new adds their main folder,
excludes what they don't want before the first scan, and learns that
folders inside can be libraries too. A folder renamed on disk keeps
everything photoRx knows about it.

**Must keep.** Photos are never touched; old data folders open; libraries
that are not inside one another stay separate. Out of scope: photoRx
renaming folders itself (it never changes the library).

## What is in the databases today

Counted in copies; the live files were not written to.

| | photography | ALL UPLOADS | analog |
|---|---|---|---|
| Photos on disk | 356,822 | 123,541 | 4,937 |
| Flags (all picks) | 8 | 15 | 0 |
| Stars | 2 | 1 | 0 |
| Color labels | 99 | 0 | 0 |
| **Photos with any of these** | **107** | **15** | **0** |
| Edits | 9 | 0 | 1 |
| Photos with keywords | 9,840 | 8,110 | 46 |
| Titles, captions, notes | 0 | 0 | 0 |
| Excluded folders | 2 | 0 | 0 |

- **Photos marked differently in two libraries: 0.** No photo has a flag,
  star, label or edit in both.
- Marked in one and blank in the other: 122 photos (107 seen only from
  `photography`, 15 only from `ALL UPLOADS`), and 8 edits (7 and 1).
- Keywords agree on every photo that has them in both. 31 photos have
  them only in `photography`. Most keywords came from the files; the
  database does not say which were typed.
- Every photo in the two inner databases is in `photography`'s, at the
  matching path with the same fingerprint.

## The SQL idea

`photography`'s index already holds every inner photo, with a longer path.
So an inner library is not a second database, it is a condition:

```sql
-- "ALL UPLOADS" is every path between these two ("0" sorts right after "/")
WHERE path >= 'ALL UPLOADS/' AND path < 'ALL UPLOADS0'
```

This is a **prefix range scan**: paths are kept sorted in an index, so
SQLite jumps to the first and reads on to the last. Counting those 125,373
rows takes 4 ms.

The merge is a **join on path**: put `ALL UPLOADS/` in front of the inner
path, find that photo in `photography`, and copy the mark across under
`photography`'s number for it.

## What it saves on the NFS share

The databases are on the local disk, so SQL costs the share nothing. What
costs is listing folders and reading the headers (up to 512 KB a photo).

| | Today | Shared |
|---|---|---|
| First opening of an inner library | list its folders (7 s, 1 s), then read headers: up to 60 GB, about 30 min for `ALL UPLOADS`; 2.4 GB, 66 s for `analog` | nothing to read |
| A new photo | its header read once per library | once |
| A release that rereads headers (two have) | those 30 min again for `ALL UPLOADS` | only `photography`'s own |
| Opening an inner library later | a quick scan of its 570 or 150 folders | the same |

The 30 min is worked out from the logged rate, about 70 photos a second;
the rest is from the log. The first openings are already paid for, and
thumbnails were always shared. So for these three libraries the gain is
mostly one set of marks; the time comes back with new photos, later
releases and any inner library added from now on.

## The shape proposed

- **The outermost library owns the index.** The scanner, headers and
  marks keep using paths from its top. An inner library only narrows what
  is shown and scanned: the top of the folder tree, search, scans, and
  where Import starts. (The other way, cutting the prefix off every path
  going in and out, touches far more code.)
- `config.toml` says so, and goes to version 2; the schema goes to 8. Both
  make an older photoRx refuse to start, rather than open the shared
  database as if `ALL UPLOADS` were all of it and mark the rest missing.
- Loose `.phrx` projects (kept by full path) belong to every view.
- **Delete must change first.** Today it removes the library's database
  folder; for an inner library that would now be `photography`'s.
- Import compares a card with the whole shared index, so it also knows
  photos that are elsewhere in `photography`.

## How it works

### Two databases that are there already

Only for data folders from before 0.20.0: a new one never has two databases
for the same photo.

- A photo marked in both: a mark beats a blank, and where both have one the
  later change wins, flag, stars, label and texts each on their own. Of two
  edits, the later. Keywords are added together.
- Proposed, simpler than first agreed: what lost is not kept in a table with
  commands of its own, since the backup below has it.
- The merge runs at the first start of 0.20.0, as schema updates do.
  `photorx merge --dry-run` says what it would do and changes nothing.
  1. **Backups:** each database to its own `backups/before-shared-index.db`,
     and `config.toml` beside itself; pruning never takes them. No copy, no
     merge: photoRx starts with the libraries separate and says why.
  2. **One transaction,** written only to the outer database, reading the
     inner marks from the copies, and noting which libraries are in.
  3. **`config.toml`** replaced in one step.
- Stopped during 2, SQLite undoes it and the next start runs it again;
  between 2 and 3, the note says only 3 is left.
- Going back: stop, put back the outer copy and `config.toml`, install
  0.19.2. Marks made since are not in the copies.
- Rehearsed on copies: 0.3 s, 122 marked photos and 10 edits, none lost;
  killed just before the end, it opened as it was and a second run finished.

### Settings

- Excluded folders are one list, on the shared index. Excluded in the outer
  library is excluded in every library inside it. An inner library shows and
  changes its own part. A folder that is a library cannot be excluded whole;
  if one is already so at the merge, it keeps its own database.
- Import's folder is each library's own.

### Adding a library

- One page, on the first start and from Settings: choose the folder, exclude,
  add. Layout and words: the options page.
- Nothing is scanned until Add. The page lists folders one level at a time as
  they are opened (`GET /api/dirs` does this now), so it cannot say how many
  photos are in them.
- So the server must run with no library yet. Today it stops without one, and
  the desktop app asks with the system's dialog and scans at once.
- Adding a folder inside a library makes a view: nothing is scanned.
- Adding the outer library later starts its index from the inner ones (128,478
  photos in half a second on copies), then scans only the rest.

### Removing a library

- **Remove is soft, for any library, in any order:** it leaves the list, and
  its index stays. Adding the folder again finds it. The outer one can go
  while inner ones stay, since the index they share stays too.
- **Forget** is a separate choice, off by default: it deletes the index and
  its backups. Only for an outer library, and refused while a library inside
  it is listed.
- Today's Delete removes the library's database folder, which for an inner
  library would now be the outer one's. A test guards this first.

### A folder renamed on disk

Tried with 0.19.2 on a throwaway library: flags, stars, keywords and an edit
all follow a renamed folder, with photoRx running or stopped. Three things are
wrong today:

1. **It opens every photo under the folder,** one after another, to check its
   fingerprint: 56 ms each on the NFS share, so near two hours for `ALL
   UPLOADS`, though one name changed.
2. **It does so inside a write transaction** (read in `scan.rs`, not timed), so
   saving a flag would fail for as long as it takes.
3. **Settings do not follow:** an excluded folder under the renamed one came
   back into the library. Import's folder and an inner library's path are kept
   by name too, so they would be lost the same way.

So:

- A photo is taken as moved, unopened, when its name, size and modified time
  match one missing photo and no other. In `ALL UPLOADS` that settles 99.4% of
  photos; the copies left (766) all have the same contents as their twins.
  Where several match, the fingerprint decides, as now.
- Fingerprints are read before the transaction starts, by several workers.
- When a folder's photos all moved to one new folder, what is kept by name
  follows: excluded folders, Import's folder, the library's own entry.
- A library whose top folder was renamed or moved shows "Folder not found"
  with a key to find it. Paths are relative to it, so nothing is scanned anew.
