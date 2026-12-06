# Brief: finding things (0.11.0)

Phil, 2026-12-06: "Write your own brief for 0.11.0. Work end to end on it.
I want to see what you come up with all the way at the end." So this brief
is Claude's, and so are its calls (marked **Decided** below), made the way
the options rounds usually go: the cheapest form that carries the idea,
reusing what exists. Everything here is on screen or in the address, none
of it in a file format, so all of it is easy to change after Phil has
tried it.

Size: big feature (three parts), built in slices.

## What exists already

- **Select mode and the selection** (D-51, 0.6.0): long press on a phone,
  click / Ctrl-click / Shift-click on a desktop; the select bar's cull bar
  sets flag, stars and color on every selected photo; the culling keys act
  on the whole selection. So the roadmap's "batch culling" is mostly
  built. Missing: dragging across photos, selecting everything, and
  growing the selection from the keyboard.
- **The filter** (0.4.0, 0.9.0): flag, colors, stars and a keyword, over
  what is open (a folder, or "All photos below" one). Photos changed so
  they no longer match stay until Refresh, outlined in red.
- **All photos below** (D-39): "View all pictures in this folder" at the
  top of a folder's subfolder list. For the library root that is the
  whole library, but nothing calls it that, and it is a scroll away.

## Problem

1. Choosing 40 frames of a shoot to reject means 40 clicks or a long press
   and 39 taps. A drag should do it.
2. "The beach photos from June on the X100" cannot be found unless they
   sit in one folder. File name, camera, lens, date, file type, title and
   caption are all in the index, and none can be searched or filtered.
3. The whole library as one grid exists but is hidden.

## Moment of use

- On the desktop, mouse in hand, going through a card's import: drag over
  a run of misfires, press X.
- On the phone, thumb on the grid: hold a photo, slide down over the next
  dozen, tap reject.
- Anywhere: "where is that photo of the red door": type "door", or tap
  the camera it was shot on and the year.

## Done looks like

- **Select by dragging**, on both: a mouse drag from one photo to another
  selects the run between them, live, the grid scrolling when the pointer
  nears an edge; on a phone, a long press that keeps moving does the same.
  **Ctrl+A** (Cmd+A) selects every photo shown, and **Select all** sits in
  select mode's header. **Shift+arrows** grow the selection from where it
  started, as in Finder.
- **Find**: a search key in the view row opens the Find sheet. Words typed
  there match file name, folder, title, caption, notes, keywords, camera
  and lens. Below the field: the file types, cameras, lenses and years in
  what is open, each with its count, to tap, and a date range. The grid
  follows as you type or tap. The key then says what it finds ("door ·
  X100V · 2024"), as the keyword key does.
- **All photos** heads the folder list: the whole library in one grid,
  where search and filters cover everything. A folder search that finds
  nothing offers to search all photos instead.

## Decided

1. **Drag selects a run in grid order, not a rectangle.** The grid is a
   time line; "from this shot to that one" is the selection people want,
   and it is what Shift-click already does. A rectangle (Finder's marquee)
   would select a block across days at a row break. Ctrl (Cmd) held while
   dragging adds the run to what is selected.
2. **Touch: long press, then slide.** Google Photos' gesture: the hold
   starts select mode as now; moving without lifting selects the run, and
   the page does not scroll meanwhile (it scrolls by itself near the top
   and bottom edges). A plain swipe still scrolls.
3. **One Find sheet, not a row of new keys.** The filter deck is full on a
   phone (two rows). One key (a magnifier, Lucide `search`) beside the
   keyword key opens a sheet like the keyword list. Options weighed: (A) a
   search field always on screen as a third row: costs 50 px of every
   phone's grid for something used now and then; (B) separate keys for
   type, camera and date: three more keys on a full row; (C) one key and
   a sheet: one key's room, everything in one place. **C.**
4. **Search is free text; the rest are lists with counts.** Words all must
   match (each anywhere: `door red` finds a red door); `"quoted words"`
   match together; `-word` leaves out photos with it. Case aside (not
   accents: `cafe` does not find `café`), a word matches inside a field (`x100` finds `X100V`). The lists
   come from the photos open, so they never offer what is not there.
   Within a list, several taps mean any of them (JPEG or RAW); between
   parts, all (RAW and X100V and 2024).
5. **File types as the grid's labels, raws together.** JPEG, RAW (RAF,
   CR2, DNG and any other camera raw), TIFF, PNG, WebP, AVIF, PSD, GLRX:
   what people mean by "type", not one chip per extension.
6. **Dates: years to tap, and From / To.** The years in view as chips
   (most searches are "that summer"), and two date fields for an exact
   range (the phone's own date picker). Photos with no capture date drop
   out once a date is set.
7. **Search covers what is open,** as every filter does (Lightroom's
   model: the filter bar filters the current source). The whole library
   is one tap away as All photos, and an empty folder search links there.
8. **The server answers the words, the page the lists.** Words need
   titles, captions, notes and keywords, which the grid does not load, so
   the server matches them (`GET /api/search`, like the keyword filter's
   list of photos). Type, camera, lens and date are in the grid's own
   list (camera and lens added to it), so those filter instantly and
   count on the page.
9. **Stacks and bursts match if any file in them does,** as the keyword
   filter does: RAW shows the JPEG+RAW stack.
10. **In the address,** like the rest of the filter: `q=`, `type=`,
    `camera=` and `lens=` (repeated for several), `from=` and `to=`. A
    bookmark or a reload keeps the search.
11. **Keys.** `/` opens Find with the cursor in the field (the web's usual
    search key, and free: Ctrl+F stays the browser's). Enter or Escape
    closes the sheet, keeping what was set.

## Must keep

- Every culling key, gesture and filter as today; select mode as D-51.
- Photos changed so they no longer match stay until Refresh (outlined).
- The grid stays smooth at 100,000 photos (All photos streams as now).
- No schema change: everything searched is in the index already.

## Out of scope

- Saved searches ("Save this view", postponed).
- Searching by exposure (ISO, aperture, shutter, focal length): later, if
  wanted; the sheet has room for it.
- Faces, places, similar photos: no models, no network.

## States

- Nothing open; a folder with no camera data (scans: the camera list just
  does not show); a year with one photo; 100,000 photos.
- Search with no result: "No photos here match. Search all photos"
  (unless already there).
- Phone and desktop, touch and mouse and keyboard, light and dark.
- Long camera and lens names: truncated with an ellipsis, full name as a
  tooltip.

## Slices

1. Selection: drag (mouse and touch), select all, Shift+arrows.
2. All photos in the folder list; the empty search's link to it.
3. Server: camera and lens in the photo lists, `GET /api/search`.
4. The Find sheet, the filter's new parts, the address, `/`.
5. Docs: SPEC D-68, VOCAB, CHANGELOG, ROADMAP.

## Reversibility

Easy: no saved files, settings or schema change. New names: the Find
sheet, the address's new keys, `GET /api/search`.
