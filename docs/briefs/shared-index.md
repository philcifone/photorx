# Brief: a library inside a library shares its index (0.20.0)

Size: big feature in the backend, almost nothing on screen. Hard to undo:
it moves decisions between databases and changes `config.toml` and the
schema. Not built; four questions wait for Phil (below, each with one
option recommended).

**Problem.** `ALL UPLOADS` and `analog` are folders of `photography`, and
all three are libraries with a database each. A photo picked in one is
blank in the other, and photoRx reads the same files once per database.

**Moment of use.** Culling a shoot in `ALL UPLOADS`, then opening
`photography` to find the picks among everything else.

**Done looks like.** One set of marks, whichever library is open. Opening
an inner library needs no first scan. Nothing marked today is lost.

**Must keep.** Photos are never touched; old data folders open; libraries
that are not inside one another stay separate. Out of scope: anything new
to see beyond a changed sentence or two in Settings.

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

## Questions

### 1. A photo marked differently in both

- **A (recommended). The newest wins, and the other is set aside.** Flag,
  stars, label and texts are taken one by one: a mark beats a blank, and
  where both have one, the later change wins. Of two edits, the later one.
  Keywords are added together. What lost is kept in a table, `set_aside`.
  To get it back: `photorx set-aside` lists them, `photorx set-aside use 3`
  swaps the two, so the swap can be undone too. No screen, since there are
  no such photos today.
- **B. The outer library always wins**, the inner is set aside. Easier to
  predict, but an old mark can beat yesterday's.
- **C. Ask for each photo.** The most control; a new screen for 0 photos.

The catch in A: a mark cleared in one library but not the other comes back,
and so does a keyword removed in only one.

### 2. Settings each library has of its own

Excluded folders:

- **A (recommended). One list, on the shared index.** An inner library
  shows and changes the part inside it. The merge adds the lists together.
  Excluding a whole folder that is itself a library is refused; if that is
  already so at the merge, that library keeps its own database.
- **B. A list per library.** A folder could be hidden in one and shown in
  the other, but it is then scanned anyway, and every query must filter.

Import's folder:

- **A (recommended). One per library.** `photography` keeps
  `ALL UPLOADS/2026`, `ALL UPLOADS` gets the same folder as `2026`, and
  `analog` starts at its top until used.
- **B. One for all,** the last used; often outside the library that is open.

### 3. Adding the outer later, removing one

Adding the outer library after the inner ones:

- **A (recommended). The new index starts from the inner ones.** Their
  photos, headers and marks are copied in, then the scan reads only the
  rest. Tried on copies: 128,478 photos in half a second, instead of up to
  63 GB read again. It is the same routine as the merge, with one more step.
- **B. Scan everything, then merge the marks.** Less code, all that reading.
- **C. Keep them separate** until asked to join.

Removing an inner library:

- **A (recommended). Only its name goes.** Its marks stay in
  `photography`; adding it again brings it back at once. The Delete
  question must say this, since today it says the marks go.
- **B. Its marks go too,** from `photography` as well.

Removing the outer library while inner ones remain:

- **A (recommended). Refused,** naming the inner libraries to remove first.
- **B. Split it:** each inner library gets its own database again, then the
  outer one is deleted. More code, for something rare.

### 4. How the merge runs

- **A (recommended). By itself, at the first start of 0.20.0,** as schema
  updates do, with the result in the log. Before that,
  `photorx merge --dry-run` prints what it would do and changes nothing.
- **B. A button in Settings.** Nothing moves until pressed, but both ways
  of working must be kept going until then.
- **C. Only the command.**

Whichever starts it, the steps are the same:

1. **Backups.** Each database to its own `backups/before-shared-index.db`,
   and `config.toml` beside itself; the daily pruning never takes them. No
   copy, no merge: photoRx starts with the libraries separate and says why.
2. **One transaction,** written only to `photography`'s database. The inner
   marks are read from the backup copies. The same transaction notes which
   libraries are in.
3. **`config.toml`** is replaced in one step, pointing the inner libraries
   at the shared index.

**If it stops halfway:** during 2, SQLite undoes all of it at the next
opening and the merge runs again. Between 2 and 3, the note says the marks
are in, so only 3 is done.

**Going back:** stop photoRx, put back `photography`'s copy and
`config.toml`, install 0.19.2. The inner databases stay where they are,
untouched, until Phil deletes them (305 MB with their backups). Marks made
after the merge are not in the copies, so going back is cheap in the first
days and dearer later.

**Rehearsed on copies:** the merge took 0.3 s and ended with 122 marked
photos and 10 edits, none lost. Killed just before the end, the database
opened as it was before, and a second run finished. Not rehearsed: two
marks on one photo, since there are none; tests will make some.
