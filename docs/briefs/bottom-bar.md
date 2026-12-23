# Brief: the editor's bottom bar opens (0.18.0)

Size: feature. Options round:
`docs/options/2026-12-23-bottom-bar.html`, chosen: 1A's place
and behavior in 1C's look (the bar's surface, square corners, no handle),
with 2B, 3A and 4A. photoRx only.

**Problem.** On a phone the bar under the editor cuts the file name off, and
leaves out the format and file size. With a crop, the sizes, render time,
Saved and version take the whole line, and the name gets no room at all.

**Moment of use.** Mid-edit, mostly on the phone with a thumb: which file is
this, what was it shot at, a keyword or two, and a note about the edit.

**Done looks like.** The closed bar shows enough of the name to tell files
apart. One tap on the chevron opens the photo's details, with title, caption,
keywords and notes to edit; another tap closes them.

**Must keep.** The photo uncovered, or as nearly as can be. The steps sheet's
handle as it is. Errors and notices still take the bar's place. The desktop
bar's facts. Crop still hides the bar on a phone.

**Out of scope.** Masks. New metadata fields. The loupe's panel.

**Feel.** Reuse `ExifPanel` and `MetaFields`. The chevron is the main way in
(Phil). No drag from the bar: it sits on the iPhone's home bar.

**Reversible?** Yes if notes stay the photo's own: screen only. A separate
note for the edit would need a schema version.

## States to cover

- Details loading, failed, or no camera data; long names; no title or notes.
- The sheet down to its grabber, or the Raw toolbox open, when it is opened.
- Moving to the next photo with it open; an unsaved note is saved first.
- The keyboard up on a phone: the field in use stays above it.
- An error or notice while it is open.
- Keyboard only: focus, Escape, and typing that triggers no editor key.

## Found on the way, and fixed

- The editor works the photo's size out from the preview's shape, so it can
  be a pixel off: 6240x4159 for a 6240x4160 file. The panel has the exact one.
- The bar counts a megabyte as 1,048,576 bytes and the info panel as
  1,000,000, so one file reads 2.8 MB and 2.9 MB. Use the panel's
  `formatSize` in both.
