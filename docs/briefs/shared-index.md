# Brief: a library inside a library shares its index (0.20.0)

Size: big. The backend, and a page for adding a library. Hard to undo: it moves
marks between databases, and changes `config.toml`, the schema and adds a file
format. Built on the branch `shared-index`. The page follows Phil's picks from
`docs/options/library/`: 1 A, 2 C, 3 C, 4 C with 4 A's scan bar, 5 C, 6 A, 7.

"Marks" here means flags, stars, labels, texts, keywords and edits.

**Problem.** `ALL UPLOADS` and `analog` are folders of `photography`, and all
three are libraries with a database each. A photo picked in one is blank in the
other, and photoRx reads the same files once per database.

**Done looks like.**

- One set of marks, whichever library is open.
- A library inside another opens with nothing to scan.
- Someone new adds their main folder, excludes what they don't want before the
  first scan, and learns that folders inside can be libraries too.
- A folder renamed on disk keeps everything photoRx knows about it.
- Removing a library loses nothing; forgetting its marks leaves a file that
  brings them back.

**Must keep.** Photos are never touched. Old data folders open. Libraries not
inside one another stay separate. photoRx never renames folders itself.

## The idea

The outer library's index already holds every photo of the inner one, with a
longer path. So an inner library is not a second database but a condition, a
**prefix range scan** over paths that are kept sorted:

```sql
-- "ALL UPLOADS" is every path between these two ("0" sorts right after "/")
WHERE path >= 'ALL UPLOADS/' AND path < 'ALL UPLOADS0'
```

Counting its 125,373 rows takes 4 ms.

- **The outermost library owns the index.** An inner one narrows what is shown
  and scanned: the folder tree, search, scans, where Import starts.
- `config.toml` goes to version 2 and the schema to 8, so an older photoRx
  refuses to start instead of marking every photo outside the inner folder
  missing.
- Loose `.phrx` projects (kept by full path) belong to every view.
- Import compares a card with the whole shared index.

**What it saves on the NFS share.** Each photo's header is read once, not once
per library. For `ALL UPLOADS` that is up to 60 GB and about 30 minutes, at the
first opening and at any release that reads headers again. The databases are on
the local disk, and thumbnails were always shared.

## Adding a library

- One page, on the first start and from Settings: choose the folder, exclude,
  add. Nothing is scanned until Add.
- It lists folders one level at a time, as they are opened, so it cannot say how
  many photos are in them.
- The server must run with no library yet. Today it stops without one, and the
  desktop app asks with the system's dialog and scans at once.
- A folder inside a library becomes a view: nothing is scanned.
- The outer library added later starts its index from the inner ones (128,478
  photos in half a second, on copies), then scans only the rest.

## Settings

- Excluded folders are one list, on the shared index: excluded in the outer
  library is excluded in every library inside it. An inner library shows and
  changes its own part. A folder that is a library cannot be excluded whole.
- Import's folder is each library's own.

## Removing, forgetting, restoring

**Remove** takes a library off the list, in any order. Its index stays, and
adding the folder again finds it. The outer one can go while inner ones stay.

**Forget** deletes the index and its backups. It is out of the way: Remove
first, then open Removed libraries, at the foot of Settings' Library section,
then Forget, then confirm. Refused while a library inside is still listed,
since they share the index.

Before anything is deleted, photoRx writes a **marks file**, reads it back and
checks it. No file, no forgetting. It stays in `<data>/forgotten/`, and can be
downloaded.

The marks file:

- Readable JSON with a version, `{"photorx_marks": 1, ...}`.
- For each photo with marks: its path, size and fingerprint, then all its marks,
  notes included, with the edit's steps as the database holds them, and when
  each was changed. No pictures, so it stays small.
- The library's folder, its excluded folders, Import's folder, and the
  libraries inside it.

**Restore** reads one, from `<data>/forgotten/` or uploaded:

- Adding a folder whose marks file is still there offers to put them back, with
  the same folders excluded.
- Photos are matched by path and size, then by fingerprint, so it also works
  after folders were renamed, or on another computer.
- Restored marks never erase newer ones: the merge's rule, below.
- Photos not found are counted and named, and the file is kept to try again.
- The photos are scanned again, since the index went too.

Today's Delete removes the library's database folder, which for an inner library
would now be the outer one's. A test guards that before anything else is built.

## A folder renamed on disk

Tried with 0.19.2 on a throwaway library: flags, stars, keywords and an edit all
follow a renamed folder, with photoRx running or stopped. Three things are wrong:

1. It opens every photo under the folder, one after another, to check its
   fingerprint: 56 ms each on the share, near two hours for `ALL UPLOADS`.
2. It does so inside a write transaction (read in the code, not timed), so
   saving a flag would fail for as long as it takes.
3. Settings do not follow: an excluded folder under it came back.

So:

- A photo is taken as moved, unopened, when its name, size and modified time
  match one missing photo and no other. That settles 99.4% of `ALL UPLOADS`; the
  rest are copies, told apart by fingerprint as now.
- Fingerprints are read before the transaction starts, by several workers.
- When a folder's photos all moved to one new folder, what is kept by name
  follows: excluded folders, Import's folder, the library's own entry.
- A library whose top folder was renamed or moved says "Folder not found", with
  a key to find it. Nothing is scanned anew.

## Merging the databases there are today

Only for data folders from before 0.20.0. Counted in copies:

| | photography | ALL UPLOADS | analog |
|---|---|---|---|
| Photos on disk | 356,822 | 123,541 | 4,937 |
| With a flag, star or label | 107 | 15 | 0 |
| Edits | 9 | 0 | 1 |
| Marked differently | 0 | 0 | 0 |

Every inner photo is in `photography`'s index, at the matching path.

- The rule: a mark beats a blank; where both have one, the later change wins. Of
  two edits, the later. Keywords are added together.
- It runs at the first start of 0.20.0. `photorx merge --dry-run` says what it
  would do and changes nothing.
  1. **Backups** of each database (`backups/before-shared-index.db`) and of
     `config.toml`, never pruned. No copy, no merge: the libraries stay separate.
  2. **One transaction,** written only to the outer database, reading the inner
     marks from the copies, and noting which libraries are in.
  3. **`config.toml`** replaced in one step.
- Stopped during 2, SQLite undoes it and the next start runs it again. Between 2
  and 3, the note says only 3 is left.
- Going back: stop, put back the outer copy and `config.toml`, install 0.19.2.
  Marks made since are not in the copies.
- Rehearsed on copies: 0.3 s, none lost. Killed just before the end, it opened as
  it was, and a second run finished.

## Order of building

1. The guard on Delete, then views and the merge.
2. Renamed folders.
3. The marks file, Forget and Restore.
4. The page for adding a library.
