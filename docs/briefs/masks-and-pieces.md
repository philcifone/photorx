# Brief: masks, and duplicating a piece (0.18.0, part 2)

Size: big feature, shared with glitchRx throughout. Options round:
`docs/options/masks/index.html` (serve `docs/options`, open `/masks/`),
nine topics, 28 questions, picked 2026-12-23. Second round:
`docs/options/masks-2/index.html` (open `/masks-2/`), seven questions, picked
2026-12-24. The picks of both are below. What is planned, where each part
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

## Picked

Numbers are the round's questions. "Tentative" may still change.

| | Pick | With |
|---|---|---|
| 1.1 | A, the real mask, live | |
| 1.2 | C, a soft-edged cursor | The fade in the ring is the brush's real falloff |
| 1.3 | A, magnifier for small brushes | Stays in one place, off the photo if there is room, else a corner; changes side only when the finger gets near. A switch in Settings, off by default |
| 2.1 | A, views behind the apple | |
| 2.2 | A, four swatches | In Gruvbox colors |
| 3.1 | A, a mask screen | |
| 3.2 | A, two tabs | Hardness and Feather must explain themselves |
| 3.3 | A, add menu in three groups | |
| 3.4 | A, words, and a sign on the row | |
| 4.1 | A, one Refine slider | |
| 4.2 | B, refine shows when you lift | Settling onto the edge is part of the fun |
| 4.3 | A, grow or shrink, zero in the middle | |
| 5.1 | C, mixed with A, named **Color range** (`mountain-snow`) | Two bands, one of hues and one of grays, and tap and drag on the photo |
| 5.2 | A, up to six colors | Pins to drag on the photo, shown or hidden by a key, with the magnifier |
| 5.3 | Replaced by 5.1's two bands | |
| 6.1 | A, flow stroke by stroke | |
| 6.2 | A, pressure is your choice | A switch in Settings, off by default; on, the setting shows on the mask card |
| 7.1 | A, becomes a pen path | The tool is called **Loop**, and keeps that name and its icon afterwards, not the pen's |
| 7.2 | B, two handles on the ring | And a third, on a short dashed line, only for turning. Double tap it to level; double tap one on the ring for a circle. No hint needed |
| 7.3 | C, **Ellipse** | Replaces Radial |
| 8.1 | A, **Collage** | |
| 8.2 | `puzzle` | The step's icon, and the piece part's |
| 8.3 | It lifts when you leave mask mode | See "Collage" below. Try again on a working build |
| 8.4 | A, handles and two fingers | No Straighten key: double tap the turn handle |
| 8.5 | C, each copy placed by hand | Tentative |
| 9.1 | A, a mask part | Picked from the photo's masks: "Coat" or "Coat, copies" |
| 9.2 | B, Copy, Original or Both | |
| 9.3 | A, the glitch stays where it was | |

Second round:

| | Pick | With |
|---|---|---|
| 1.1 | C, the original photo, with a switch | |
| 2.1 | A, you save a mask to the list | Keys are icons, not text: a trash can deletes the mask, an export icon adds it to the list. Not "copy" |
| 2.2 | A, a change shows in every step that uses it | And a way to make it a quick mask on this step only |
| 2.3 | A, a Masks card over the steps | It folds |
| 3.1 | A, the bands belong to the color tapped | |
| 4.1 | A, a turning handle on a dashed line | |
| 5.1 | B, every mask tool | Nothing lifts while the mask is being worked on |

## The list of masks

**A photo keeps a list of named masks, and any step can use one**, as
glitchRx's Pictures library works (tiles that count their users; Remove waits
until nothing uses it). It is called **Masks**, since "Library" is the photo
library.

- **A quick mask** belongs to one step, as every mask does today. Every step
  keeps its own mask tools; the list is on top of that.
- **Adding to the list:** the export icon on a quick mask. Or make one from
  the list, with no step.
- **Using one:** a kind of part, in the add menu. So it mixes with others:
  the coat, minus a gradient.
- **Linked:** changing the mask changes every step that uses it. **Make it a
  quick mask** cuts the link for this step, which then has its own to adjust;
  the one in the list stays as it was. The mask screen says how many steps
  use it.
- **Per photo**, kept in its setlist and project. Outlines rarely fit another
  photo; a list across photos is out of scope.
- **Collage outlines are in it too**, and so are the placed copies: "Coat"
  and "Coat, copies". A later step picks either (9.1, 9.2).
- **Not a step.** A step changes the picture and has a place in the order; a
  mask does neither.

## Collage

- **Outlining is ordinary mask mode**, with every tool. A corner can be
  missed and dragged again, a brush lifted, a part added: nothing jumps out.
- **Its controls**, picked 2026-12-24 (`docs/options/collage-2/`): they live on
  the step's card. Cut is a scissors key that glows, and Move comes beside
  it once something is cut. Neither turns on by itself (2026-12-26: it opened
  on Cut, which led on to Move, and presses undid that); both can be off. Any number of shapes can be cut
  before leaving Cut, and each new shape is a new piece.
- A new copy lies in place, with its outline: no jump, and no keys on the photo.
- The copy in hand has a frame: corners to size it, a handle to turn it. No
  sliders; the numbers show on the photo during a drag. Another copy is a key,
  or a drag out of the original.
- The card has no mask of its own, only opacity. Each cut shape has its own
  opacity and feather.
- Never say "circle what you want": it sounds as if the app finds the figure.
- An empty outline lifts nothing. Only Collage lifts: on any other step a
  closed shape is a mask and nothing more.

## Leaving a mode

Entering one mode leaves the one before it, **keeping its work**. Mask mode
ends on Done, folding the step, Edit mode, another step's mask, Crop, Raw and
Retouch. Today it goes on through a fold and into Edit mode; Retouch ends on
a fold but not on Edit mode. Zooming, comparing and undo do not end it. One
function for all of them, so a new mode cannot forget.

## Shapes stay on the photo

A dragged pen point, corner or whole shape stops at the photo's edge, so it can
always be reached again. Today a point can be dragged under the edit pane.
A feathered shape is still full at the photo's edge, since the blur extends
the edge pixels. Curve handles may go past it, or a curve could not follow the
edge; they come back by moving their point. Old setlists with points outside
are left alone until dragged.

## Color (5.1 to 5.3)

A color range finds a color, never a thing: a brick and a coat of the same
red are both taken, whichever control is used. The answer is a second part
(intersect with an outline). Each color is a pin with its own span on both
bands. Grays have no steady hue, so near gray only the gray band counts.

## Still to settle

- Words for Hardness and Feather.
- An icon for a mask from the list, as a part (`venetian-mask` for now).
- Gruvbox blue is grayish, and green matches the handles: try both on photos.

## The engine (technical; the lead's call unless Phil objects)

All in one new setlist version, so there is one migration. An older build
refuses a newer setlist already, so nothing is dropped quietly.

- **Order of a part's edge work:** shape, grow, refine, feather. Grow first,
  so refine corrects it; feather last, so it is always as soft as asked.
- **Refine** is a guided filter with the original photo's color as the
  guide. Its radius is a
  share of the longer side. A zoomed patch must be made with a margin of
  that radius, or its edges will not match the whole. The same goes for grow.
- **Flow and pressure:** a flow per stroke, and an optional list of
  pressures beside the points. A stroke still keeps the largest value at each
  pixel, so it does not depend on dab spacing.
- **Color** keeps, for each sample, its color, where it was picked (for the
  pin), and its span in hue and in light, compared in OKLab.
- **Loop** writes a `path`, marked as a loop so the part keeps its name.
- **Ellipse** is a new shape with the rectangle's center, size and angle.
  `radial` stays readable and renders as before.
- **Live in the browser:** the brush, feather, grow and refine are needed in
  TypeScript too. Tests hold both to the same small masks. After release the
  server's mask still replaces the browser's, and should be the same to the
  eye.

### How steps name masks and pieces

A step's number changes when steps move, so
nothing may hold it. Masks and pieces are tables of their own, as groups
are, and steps point to them.

```toml
[[mask]]               # the list
name = "Coat"
[[mask.op]]            # parts, as any mask

[[piece]]              # a mask from the list, and where its copies go
mask = 1
[[piece.copy]]
offset = [-0.3, 0.02]  # and scale, angle, flip

[[step]]
effect = "collage"
pieces = [1]           # any number; order = [[piece, copy], ...] is optional

[[step]]
effect = "bitcrush"
[[step.mask.op]]
shape = "piece"        # or shape = "mask", mask = 1
piece = 1
which = "copy"         # copy, original, both
```

| What happens | Result |
|---|---|
| Steps reordered or grouped | Nothing to update |
| The Collage step deleted | Its mask stays in the list. The piece stays while a step uses it, so the glitch stays where it was |
| The Collage step switched off | The copy is not drawn; masks still work |
| Smushed | Masks and pieces stay in the setlist outside the smush, a one-way smush included |
| The Collage step duplicated | The new step gets its own piece, on the same mask |
| A mask in use removed from the list | Not allowed until nothing uses it |
| Pasted into another photo's setlist | The masks and pieces it uses go along |

- **What a mask reads.** Painted and drawn parts read nothing. Color,
  Brightness and Refine read the original photo, before any step (after a
  one-way smush, the smushed picture), so a mask is the same on every step and
  saving it to the list never shifts it. Color and Brightness parts
  get a switch to read the picture at their step instead, for masking by what
  an effect made; a listed mask always reads the original. Brightness reads
  the step today, so old setlists open with that switch set.
- A listed mask may use another only if that makes no circle.

The engine lets a Collage step have a mask of its own, limiting where the
copies land; the apps do not offer one.

### Other needs

- An engine step that reads one place and writes another. A patch needs the
  source area too, wherever it is on the photo.
- The piece sent to the browser as a picture with transparency, for the drag.
- glitchRx crops before its steps, photoRx after. In glitchRx a piece
  outside the crop has no pixels to copy: the outline is limited to the crop.

## States to cover

- No parts yet; a loop not yet drawn; a color not yet picked.
- A Collage step with no outline yet.
- An empty mask list; a mask used by many steps, changed from one of them.
- **Removing a mask's last part removes the mask today, so the step then
  shows everywhere.** That must not happen to a mask that loses its Piece
  part: it would glitch the whole photo.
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
color range; flow and pressure; loop and ellipse; the mask list;
the Collage step; the Piece part.
