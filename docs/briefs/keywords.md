# Brief: keywords and metadata (0.9.0)

**Decided** (Phil, 2026-12-05, D-66): every recommendation. 1 A (read the
files' keywords in once), 2 A (info panel and a selection sheet), 3 yes
(the keyword list), 4 yes (keywords, title, caption, notes; dates and
places later). Building in the slices below, on branch `keywords`.

Size: big feature (a schema change, new controls in the loupe and in
select mode, a new filter). Follows `~/.claude/feature-design.md`: this
brief and its options round come before any code.

SPEC section 8 already settles the ground rules: keywords are
hierarchical (`places/philly`); title, caption and notes are plain text;
all of it lives in photoRx's database, never in the photo's file. The
`decisions` table has had `title`, `caption` and `notes` columns since
the first schema, unused. glitchRx has no keywords, so there is nothing to
copy (checked 2026-12-05).

## The brief

**Problem.** Culling decides what is good, but nothing records what a
photo *is*: where, who, which trip, which project. Finding "the Baltimore
museum photos" later means remembering a folder. There is no way to write
a title or a caption that travels with an export.

**Moment of use.** Two moments:

- Right after culling a shoot, on the phone or the desktop: select a batch
  (select mode, D-51) and give them all `travel/baltimore`, `museum`.
- Looking at one photo in the loupe: add a keyword or two, give it a title
  or a caption, jot a note ("print this at 8x10").

**Done looks like.** Any photo, or a selection, can carry keywords, a
title, a caption and notes. The filter row can show just the photos with a
keyword (a parent such as `travel` includes `travel/baltimore`). Keywords
already written into the files by other programs show up without retyping
them. Exports carry the keywords, title and caption, so a JPEG sent
somewhere, or a DNG glitched in glitchRx, still says what it is.

**Must keep.**

- The library's files are never changed (SPEC 2). Metadata lives in the
  database; it leaves only inside exports, and later as XMP sidecars in
  the data folder (0.11.0, D-4).
- Decisions outlive paths (D-11): keywords follow a photo that is renamed
  or moved, as flags do.
- Culling stays as fast as it is: nothing new in the way of P, X, U, the
  stars and the colors.
- Old data folders open (schema 5 to 6, with a migration).

**Out of scope.** Writing into the original files. XMP sidecars (0.11.0).
A search box across every field (0.10.0, with the filter bar). Automatic
tagging, faces, places from GPS. Synonyms. Editing the camera's own
metadata (date, location); see question 4.

**Feel.** Tags as chips, like a mail app's address field: type, pick from
what exists, Enter adds. Nothing like Lightroom's keyword panels (D-12).

**Reversible?** Mostly not: the database schema and the way keywords are
written into exports are formats. Both are versioned. The screens are
easy to change.

## What is in the files already

Read from `~/Pictures` with exiftool (read-only), 2026-12-05:

| Keywords in the file | Photos |
|---|---|
| `DC, travel, museum` (IPTC) | 1,237 |
| `personal` (IPTC) | 25 |
| `balitmore, travel, art` | 1 |
| Film scan details (`Philadelphia, Pa, Fuji GW680iii, Kodak Ektar 100, ...`) | 1 |
| darktable's own tags in its sidecars (`darktable|format|raf`, `darktable|exported`) | 3 |

Titles or captions in the files: 1 photo.

So most of the library already carries a keyword set by something else,
one of them misspelled ("balitmore"). That makes reading them in, and
being able to rename a keyword everywhere, worth having in this release.

## Questions for Phil

1. **Keywords already in the files.**
   - **A. Read them in once** as ordinary photoRx keywords, when a photo is
     first indexed (and once for the library already indexed). After that
     they are yours: remove, rename, add. darktable's own `darktable|...`
     tags are skipped. Its `|` hierarchy becomes `/`.
   - B. Show them read-only beside photoRx's own ("in the file: DC,
     travel, museum"), never mixed.
   - C. Ignore them.

   Recommended: **A**. One list per photo is the simplest thing to think
   about, and nothing is lost: the file still has its own.

2. **Where keywords are edited.** Sketches below. Recommended: **A**.

3. **A keyword list for the whole library** (every keyword with its count;
   rename, merge, delete everywhere), in this release? Recommended: **yes**,
   small, in Settings or the filter's keyword picker. "balitmore" is the
   case for it.

4. **"Metadata editing": which fields?** Recommended for 0.9.0: keywords,
   title, caption, notes. Correcting the capture date or adding a
   location (photos from a camera with a wrong clock, film scans) is a
   good later item: it overrides what the camera wrote, so it changes
   sorting and stacks (D-22), and deserves its own brief. In or later?

## Options round: where keywords are edited

### A. In the info panel, and a sheet for a selection (recommended)

The loupe's info panel (`i`) gets a section above the EXIF rows. In select
mode, the action bar gets a Keywords action that opens a sheet for every
selected photo. Reuses the panel and the select bar that exist.

```
 Loupe, info panel open                 Select mode, 7 selected, Keywords
 ┌─────────────────────────────┐        ┌─────────────────────────────┐
 │ Title  ___________________  │        │ Keywords for 7 photos       │
 │ Caption __________________  │        │ [travel ×] [museum ×]       │  on all 7
 │ Keywords                    │        │ [DC ·3/7] [art ·1/7]        │  on some: tap = all
 │ [travel ×] [museum ×] [DC×] │        │ + add a keyword _______     │
 │ + add a keyword ______      │        │   travel/baltimore          │  suggestions
 │ Notes  ___________________  │        │   travel/dc                 │
 │ ─────────────────────────── │        │                       Done  │
 │ Camera  X-T5   ISO 400 ...  │        └─────────────────────────────┘
 └─────────────────────────────┘
```

Cost: the info panel grows; title and caption take two rows even when
empty (they could fold into "+ title" until used). Clear: one place per
photo, one per selection.

### B. A Keywords sheet of its own, the whole tree, tap to toggle

A tag button in the loupe's top bar and in select mode opens one sheet:
every keyword in the library as a tree, each a toggle for the photo or the
selection, with a field to add new ones. Title, caption and notes stay in
the info panel.

```
 ┌─────────────────────────────┐
 │ Keywords: DSCF5390          │
 │ ▾ travel                 ✓  │
 │     baltimore               │
 │     dc                   ✓  │
 │   museum                 ✓  │
 │   personal                  │
 │ + new keyword ______        │
 └─────────────────────────────┘
```

Cost: a new sheet and a new button; long once the library has hundreds of
keywords. Good for picking among a small fixed set.

### C. Keyword painting

Pick a keyword, then every tap on a photo in the grid adds it (tap again
removes it), until Done. Fast for tagging scattered photos on a phone
without select mode.

Cost: a new mode, which select mode already half covers. Better as a later
addition to A than instead of it.

## The states (feature-design 5)

- **Empty:** a photo with nothing: the section shows "+ title", "+ add a
  keyword" and so on, one line each, not empty boxes.
- **Many:** a photo with 20 keywords: chips wrap; the panel scrolls.
  A selection mixing keywords: "on some" chips say how many (`·3/7`).
- **Long:** a long title or caption: the field grows to three lines, then
  scrolls.
- **Phone and desktop:** the panel is the bottom sheet on a phone. On a
  desktop, `K` (if free) puts the cursor in the keyword field; Enter adds,
  Backspace in an empty field removes the last chip, Escape leaves.
- **Saving:** as the culling keys do: at once, no Save button, one undo
  takes a batch change back.
- **Error:** a save that fails shows the existing error line and keeps
  what was typed.
- **Screen readers:** chips are buttons ("Remove keyword museum").

## Under the hood (for the record)

- **Schema 6:** `keywords (id, path UNIQUE)`, case kept, matched without
  case, `/` between levels; `photo_keywords (owner_id, photo_id,
  keyword_id)`. Parents are implied by the path, not stored. A keyword no
  photo uses any more is dropped.
- **Reading the files:** IPTC Keywords, XMP `dc:subject` and
  `lr:hierarchicalSubject` (the hierarchy, `|` to `/`), and darktable's
  sidecars beside the photo, read-only, during the header pass. photoRx
  reads EXIF with `kamadak-exif` today, which does not read IPTC or XMP,
  so this is a small reader of its own (the XMP packet is plain XML; IPTC
  is a short binary list).
- **Into exports:** an XMP packet with `dc:subject`, `lr:hierarchicalSubject`,
  `dc:title`, `dc:description` (the mapping SPEC 9 already gives), in
  JPEG, PNG, TIFF and DNG. Notes stay private: they are never exported.
- **API:** keywords on `PATCH /api/photos/{id}` and the batch
  `PATCH /api/photos` (add and remove lists, so a batch never replaces
  keywords it did not touch); `GET /api/keywords` with counts; rename and
  merge.

## Slices

1. **Store and read:** schema 6, the API, reading the files' keywords (if
   question 1 is A). Tested on the read-only fixture library.
2. **One photo:** the info panel section (title, caption, keywords, notes).
3. **A selection:** the select-mode sheet, with "on some" chips.
4. **Finding:** a keyword in the filter row (a parent includes its
   children), and the keyword list (rename, merge, delete), if question 3
   is yes.
5. **Out with exports:** the XMP packet in exported files.

Each slice works on its own and is shown before the next.
