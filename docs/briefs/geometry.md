# Brief: where Straighten and Perspective live (0.6.0)

Size: big feature (a saved-format question). Replaces part of D-58.
Decided (Phil, 2026-12-04): option A for both questions, named
`[frame]`; built as D-59.
Corners are out: they come later, if at all, as a way of setting these
same values (no new saved fields).

**Problem.** The crop screen sets the angle and the two tilts, but they
are saved as steps in the step list, while the crop is saved as a setting
of the edit. One job has two homes. A Straighten step appears in the list
after you only used the crop screen, can be moved, switched off, or
duplicated there, and the crop screen then works on "the first one". It
reads as a bug even when it works.

**Moment of use.** Straightening a horizon or a building, phone or desktop,
usually once per photo, often coming back to nudge it.

**Done looks like.** The crop screen owns the frame: crop, angle,
vertical, horizontal. None of it shows in the step list. Going back in
shows everything as left, ready to adjust. Reset in the crop screen clears
all four.

**Must keep.** The crop screen as it is now (modes, rulers, the whole
photo shown around the frame, Crop and Cancel as one undo step). The
library never written. glitchRx can take the crop screen later (D-58).

**Out of scope.** Corners, auto-straighten, lens correction, flip and
90-degree rotation (could join later in the same place).

**Feel.** Photos and Lightroom: straighten and perspective are part of
cropping, not adjustments.

**Reversible?** No: this is the saved setlist format, the part that gets
set in stone. Cheap now, because 0.6.0 is unreleased; after it ships, any
change needs a migration. Dev data with Straighten or Perspective steps
gets converted on read (a few photos on 7981 and 7982, nothing in prod).

## Question 1: where it is applied

Today photoRx crops the finished picture (D-56: every step runs on the
whole photo, the crop cuts the result), and the geometry steps sit at the
top of the list, so they run first.

- **A. With the crop, on the finished picture.** Turn, tilt, then crop,
  all after the steps. One rule: the crop screen frames the result. Steps
  (and later masks and glitch steps) never see a turned photo, so a glitch
  stripe turns with the frame, as the crop already moves over it.
- **B. Before the steps.** Turn and tilt first, steps after, crop last, as
  Lightroom does. A glitch stripe stays level in the result; masks would
  be drawn on the turned photo.

For photo adjustments (light, color) the two look the same. They differ
for sharpening (slightly better after the turn: B's order sharpens, then
A's warp softens it a touch) and for glitch steps later.

**Recommendation: A.** It matches what photoRx already does with the
crop, keeps one rule ("the crop screen frames the finished picture"), and
the sharpening difference is invisible at normal sizes. If glitch work in
0.8.0 wants B, it becomes a setting then, not a new format.

## Question 2: how it is saved

The setlist is glitchRx's format, read by the pinned glitchRx core, which
photoRx does not change during 0.6.0 (D-45). photoRx already keeps its
own steps in that file by marking them (`owner = "photorx"`) and taking
them out before the core reads the rest.

- **A. A table of photoRx's own, `[frame]`,** taken out the same way:

  ```toml
  [crop]
  x = 0.1
  y = 0.0
  w = 0.8
  h = 1.0

  [frame]            # photoRx's: turn and tilts, before the crop cuts
  angle = 3.5        # degrees, clockwise
  vertical = -20     # -100 to 100
  horizontal = 0
  ```

  No core change now. At the 0.8.0 handoff the core learns `[frame]` as
  written here, so glitchRx reads it with no conversion.
- **B. New fields inside `[crop]`** (`angle`, `vertical`, `horizontal`).
  Tidier on paper, but the pinned core refuses fields it does not know,
  so this needs a glitchRx release first: the switch to glitchRx moves
  before 0.6.0.
- **C. Keep the steps, hide them from the list.** Least code, but the
  order question stays open (a step can still sit anywhere) and the file
  still says "step" for something that is not one.

**Recommendation: A.** No glitchRx detour before the release, and the
shape is the one glitchRx adopts later. The name `[frame]` is a
placeholder; it is your call (`[frame]`, `[geometry]`, `[straighten]`).

## What else changes

- Straighten and Perspective leave the tool list and the Geometry group,
  which then holds only Crop (the group may go away; your call when we
  get there).
- The step cards for them go; the rulers on the crop screen are the only
  control.
- The thumbnail and export render the frame the same way as now.
- `.phrx` carries `[frame]` in its setlist, as it carries `[crop]`.

## Slices

1. Saved format: `[frame]` read and written, old geometry steps converted
   on read, tests. No visible change yet.
2. The crop screen sets `[frame]` instead of steps; the tools leave the
   list.
3. Docs: SPEC D-58 rewritten, CHANGELOG, VOCAB.
