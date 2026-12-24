# Brief: masks, and duplicating a piece (0.18.0, part 2)

Size: big feature, shared with glitchRx throughout. Options round:
`docs/options/masks/index.html` (serve `docs/options`, open `/masks/`),
nine topics, 28 questions, not yet picked. What is planned, where each part
lives and the order of work: ROADMAP, "Part 2". This holds the problem, the
limits, and what the engine needs for it.

**Problem.** A stroke is a flat red line until the server answers, then it
jumps; the eraser paints cream. Red hides on a red subject, and holes hide
in any overlay. A mask edge is only as good as your hand. There is no way to
say "this color", to build paint up, or to outline something fast. And
nothing can be lifted out of a photo and placed again.

**Moment of use.** Mostly on the phone, one finger on the photo and a thumb
on the sliders, mid-edit: a step is right, and should touch only the coat.
Or, playing: I want that figure twice, and only the second one glitched.

**Done looks like.** What shows under my finger is the mask I get. I can
circle a subject, let the edge find itself, and check it in black and white.
I can drag a copy of it across the photo, and a later step's glitch goes
with it.

**Must keep.**

- Masks are lists of editable parts, not images.
- The same mask lands the same in a preview, a zoomed patch and an export.
- Setlists from before open and render unchanged.
- One finger is the tool; two fingers zoom and pan.
- Several parts selected at once, copy, cut and paste.
- The venetian mask and the apple keep their meanings.

**Out of scope.** Machine learning. Filling the hole behind a moved piece.
Pieces from another photo. Masks on the raw settings, the frame or the crop.

**Feel.** The brush should feel as if it paints the photo, not a request.
Plain sliders. No new floating windows.

**Reversible?** The screen, yes. The file, no: new keys and kinds of part go
in the setlist, which both apps read. That half is settled before the engine
work, below.

## Proposed (each is a pick in the round)

- **Brush:** the real mask live; two rings; a magnifier for small brushes.
- **Views:** behind the apple, with an arrow; four overlay colors.
- **Parts:** editing a mask takes the steps' place, as the Raw toolbox does.
  Tabs for a part's settings; the add menu in three groups; a sign on each
  row for add, subtract, intersect.
- **Edge:** one Refine slider per part, live; Grow with zero in the middle.
- **Color:** tap, and drag to widen; up to six colors; Color and Light.
- **Flow:** stroke by stroke; pen pressure by choice, shown to pens only.
- **Shapes:** a lasso becomes a pen path; Radial becomes Oval, with the
  rectangle's handles.
- **The step:** named **Collage**, with the sticker icon. "Duplicate" is
  already the key on every step card that copies the step. Two tabs, Piece
  and Place; handles, and two fingers on the piece; a count that repeats.
- **Glitching it:** a mask part called Piece (Copy, Original or Both), and
  Paint out for the rest.

## The engine (technical; the lead's call unless Phil objects)

All in one new setlist version, so there is one migration. An older build
refuses a newer setlist already, so nothing is dropped quietly.

- **Order of a part's edge work:** shape, grow, refine, feather. Grow first,
  so refine corrects it; feather last, so it is always as soft as asked.
- **Refine** is a guided filter with the photo's color as the guide, on the
  picture as it reaches the step (as Brightness reads it). Its radius is a
  share of the longer side. A zoomed patch must be made with a margin of
  that radius, or its edges will not match the whole. The same goes for grow.
- **Flow and pressure:** a flow per stroke, and an optional list of
  pressures beside the points. A stroke still keeps the largest value at each
  pixel, so it does not depend on dab spacing.
- **Color** compares in OKLab: samples, a range, and how much light counts.
- **Lasso** writes a `path`. Nothing new.
- **Oval** is a new shape with the rectangle's center, size and angle.
  `radial` stays readable and renders as before.
- **Live in the browser:** the brush, feather, grow and refine are needed in
  TypeScript too. Tests hold both to the same small masks. After release the
  server's mask still replaces the browser's, and should be the same to the
  eye.

### How a mask names a piece

A step's number changes when steps move, so a mask must not hold it.
Proposed: a piece is its own table, as a group is, and the step and the mask
parts both point to it.

```toml
[[piece]]              # the outline, and where its copies go
count = 1
offset = [-0.3, 0.02]  # and scale, angle, flip
[piece.mask]           # the outline: parts, as any mask

[[step]]
effect = "collage"
piece = 1

[[step]]
effect = "bitcrush"
[[step.mask.op]]
shape = "piece"
piece = 1
which = "copy"         # copy, original, both
```

| What happens | Result |
|---|---|
| Steps reordered or grouped | Nothing to update: both still name piece 1 |
| The Collage step deleted | The piece stays while a mask uses it, and goes when none does (question 9.3) |
| The Collage step switched off | The copy is not drawn; masks still work |
| Smushed | The piece stays in the setlist outside the smush, so steps after it still find it, a one-way smush included |
| The Collage step duplicated | The new step gets its own piece |
| Pasted into another photo's setlist | The piece goes along |

Limits: an outline that reads the picture (Brightness, Color, Refine) is
made once, where the Collage step runs, and that result is used below it.
Used above the step, or after a one-way smush, it reads the picture at that
point instead, so it can differ a little. A piece's own outline cannot
contain a Piece part.

Since a Collage step's mask is its outline, it cannot also limit where the
copy lands. A group's mask can: put the step in a group.

### Other needs

- An engine step that reads one place and writes another. A patch needs the
  source area too, wherever it is on the photo.
- The piece sent to the browser as a picture with transparency, for the drag.
- glitchRx crops before its steps, photoRx after. In glitchRx a piece
  outside the crop has no pixels to copy: the outline is limited to the crop.

## States to cover

- No parts yet; a lasso not yet drawn; a color not yet picked.
- An empty Piece: Place is off until there is an outline.
- **Removing a mask's last part removes the mask today, so the step then
  shows everywhere.** That must not happen to a mask that loses its Piece
  part by itself (9.3 B): it would glitch the whole photo.
- A part switched off while edited; several selected; twenty parts.
- Zoomed in; a turned or tilted photo; a crop.
- The render slow or failed while painting: strokes stay on screen.
- A second finger landing mid-stroke: the stroke is dropped.
- Portrait photos on a phone; a 320 px wide screen; the sheet pulled down.
- Mouse, finger, pen; the keyboard ([ ] B E Enter, Escape).
- Overlay green with green handles; color blindness.
- A setlist from before; a new one opened in an older build.

## Slices

As ROADMAP's order of work. Within it, each of these can be shown alone:
the live brush and cursor; views and colors; the parts screen; the edge;
color range; flow and pressure; lasso and oval; the Collage step; the Piece
part.
