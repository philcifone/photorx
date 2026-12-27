# Brief: the save format is chosen, not assumed (0.19.0)

Size: feature. Options round: `docs/options/phase-1/index.html`, questions 2
to 5. For both apps: built here first, then in glitchRx.

**Problem.** The Export sheet opens on whatever was saved last, or on TIFF the
first time. So Save can write a large TIFF when a `.phrx` was meant, and
nothing on the way says so. Six formats and a Picture or Project switch are in
view every time, for a choice that hardly changes.

**Moment of use.** The end of an edit, on the phone or the desktop: Save, and
on to the next photo.

**Done looks like.** One setting says what a save is. It is blank until chosen,
and nothing saves until it is. After that the sheet opens the same way every
time, whatever was saved last.

**Must keep.** Every format and its own settings (quality, lossless, speed).
Save over, which writes the same file in the format it already has. Names,
folders, Include location, the setlist. Exports from the grid copy files as they
are and have no format to choose.

**Out of scope.** New formats. Several formats in one save. Batch conversion.

**Feel.** One row with its value, as in iOS Settings; not a toggle among all.

**Reversible?** Yes, if it stays in the browser's own storage as today's choice
does (question 4 A). Kept with the library it would be new in `config.toml`:
a format version and a migration.

## States to cover

- Never chosen; chosen; changed for one export; storage not available (private
  browsing: asked once per visit).
- A choice from before this: blank once, or carried over (question 5).
- A photo already saved: Save over on top, usable while the setting is blank.
- AVIF that cannot carry the photo's profile; WebP past its largest side; a
  project whose original is too big: said by the sheet, as now.
- The desktop app and a browser: Download and Save both wait for it.
- Keyboard and screen reader: the row says its name and "not chosen".
