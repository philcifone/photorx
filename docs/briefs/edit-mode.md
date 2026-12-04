# Brief: edit mode (0.6.0)

Size: big feature (a new mode, a file format). Decisions so far: SPEC D-40,
D-45, D-47, D-48 and section 15.

**Problem.** photoRx culls but cannot finish a photo. The adjustments Phil
makes to most keepers (levels, curves, HSL, a color push, an invert for
scans) mean opening glitchRx or another editor, one file at a time, and
the edit lives apart from the photo's decisions.

**Moment of use.** Right after culling a folder: the picks, one after
another, a minute or two each. On the desktop with a mouse, and on the
phone with a thumb, often over WireGuard away from home.

**Done looks like.** From a photo, one tap into Edit; add steps, drag
sliders and watch the photo change; step back to the original with a
press; move to the next pick; export the finished ones. The edit stays
with the photo, is never written into the library, and shows in the
grid's thumbnail.

**Must keep.** Culling as it is: the grid, the photo view, compare, the
keys. The neutral gray surround behind photos. The library never written
(section 2). Nothing slower in the grid.

**Out of scope.** Masks (0.8.0), raw development (0.7.0), layers,
retouching, presets, editing many photos at once.

**Feel.** glitchRx's editor in photoRx's clothes (Phil: sister apps, edit
mode should look and feel like glitchRx): its step cards, its tool rail on
a desktop and the sheet on a phone, its sliders and curve and levels
fields; with professional wording, "steps" not jams, no glitch flavor.
Lightroom's Library and Develop as the model for the switch.

**Reversible?** Screens are easy to change. Hard to change: the setlist
format photoRx writes (`owner = "photorx"`, the crop fields), `.phrx`,
and the `edits` table (schema 5). Those follow D-45 and D-47.

## User flow

1. In the grid or the photo view, the Edit tab (or E) opens the current
   photo in edit mode. With nothing chosen, it is greyed out.
2. Edit mode: the photo large, its steps beside it (below on a phone),
   and the tool groups (Light, Color, Detail, Geometry).
3. Picking a tool adds a step and opens it; sliders change the photo
   live. Each step can be switched off, faded (opacity), moved, removed.
4. Hold the photo (or press \) to see the original.
5. The arrow keys, or a strip of the folder's photos, move to the next
   photo, keeping the mode. Undo steps back through changes.
6. The Library tab (or Escape) returns to culling, on the same photo.
7. Export from the top bar renders edited photos (slice 2).

## States to cover

No steps yet (a hint where to add one); rendering (the last frame stays,
a quiet spinner); a photo that cannot be decoded (a note, no tools); a
missing file (its edit kept, marked); a step from glitchRx (locked, dimmed,
"only editable in glitchRx"); phone portrait and landscape; light and
dark; keyboard only; one photo or a folder of thousands.

## Options round

Three layouts, in chat (2026-12-04); Phil picks, combines or redirects.
