# Brief: masks (0.8.0)

Written 2026-12-05, after photoRx moved its glitchRx pin to v0.7.0.
SPEC 15.2, D-47, D-48, D-50.

Decided (Phil, 2026-12-05): SPEC D-64. (1) A, a mask belongs to a step.
(2) Brush, pen and brightness range first, then gradient, radial and
rectangle. (3) Neither A nor B in full: "can we be lazy with any fancy
perspective warps of the mask for now and fix later after usage? Only do
like scaling?" Painting maps through the crop only (glitchRx's code);
on a turned or tilted photo the stage shows the whole photo without them
while a mask is open (B, for those photos alone). (4) A, the agent's
lead. (5) A, copy now.

Size: big feature (a new way of working on the stage, in both the
desktop and phone layouts), but a copy more than an invention: glitchRx
has done the design work, and its engine already renders masks.

**Problem.** Every photoRx step changes the whole picture. To brighten a
face, darken a sky or warm one corner, there is no way but to export and
mask in another app. glitchRx has had this since its Phase 3 (D-37), and
photoRx's own SPEC promised it from glitchRx (15.2).

**Moment of use.** Mid-edit, on the desktop with a mouse or trackpad, or
on the phone with a finger: a step is set the way the sky wants it, and
now it should touch only the sky.

**Done looks like.** Any of photoRx's tools gets a mask, painted and
shaped on the photo exactly as in glitchRx: brush, gradient, radial,
rectangle, pen and brightness range, each kept as its own editable part,
added, subtracted or intersected, feathered, switched off with the
venetian mask, the red overlay hidden with the apple. A setlist with
masks opens the same in both apps.

**Must keep.** Edit mode as it is (D-50: glitchRx's editor); the crop and
frame (turn and tilts) at the end, framing the finished picture (D-56,
D-58); hold for the original, zoom, full view; old edits open unchanged.

**Out of scope.** Masks made by a model (subject, sky, people): no network
and no machine learning at runtime. A color-range mask (pick a color, the
mask follows it): new to both apps, so it belongs in glitchRx's engine
first, in a glitchRx release. Masks on the raw settings or on the frame
and crop: they stay whole-picture (a local raw adjustment is a step with a
mask: an Exposure or White balance step, masked).

**Reversibility.** The saved format is glitchRx's setlist, which has held
masks since its version 3, so nothing new is invented; photoRx's steps
start carrying `[step.mask]` tables. photoRx 0.7.0 opens such an edit
with "masks come in a later release" rather than dropping the mask. The
screen layout is easy to change; the format is not, and is already
settled.

## What exists

**In glitchRx's engine, through the pin** (`glitchrx-core::mask`, 1,561
lines): the six component shapes, modes, feather, opacity, invert,
`off`; `Mask::render` (the mask at any raster size, deterministic) and
`composite_at` (blend the step's result over its input through it, 8 or
16 bits). Positions are shares of the whole uncropped photo (glitchRx's
D-52).

**In photoRx today:**

- The setlist parser and the page's JSON already carry `mask` on every
  step (`edit/dto.rs`, copied from glitchRx); photoRx refuses it in two
  places (`edit/mod.rs` and `edit/steps.rs`: "masks come in a later
  release").
- photoRx's step runner already blends each step through
  `composite_at(before, after, None, opacity)`: a mask is the `None`.
- The editor's cuts are marked `photoRx:`: the mask half of
  `BlendSection`, the venetian mask on the step's header (`StepCard`), the
  painter and gestures in the stage (`ZoomStage`, copied from glitchRx's
  `Preview` without masks), `app.drawing`.

**In glitchRx's app, to copy** (its editor moved only four commits since
photoRx's copy, none in masks): `MaskPainter.svelte` (709 lines),
`BlendSection.svelte`'s mask half, `MaskToggle.svelte`, `lib/mask.ts` and
`lib/shapes.ts` (with their tests), the mask state in `app.svelte.ts`,
and the server's overlay (`/api/docs/{id}/mask`: the mask at preview
size as a red PNG laid over the picture).

**What makes photoRx's case easier.** glitchRx crops *before* its steps,
so it moves every mask onto the cropped canvas to render
(`mask::Frame`). photoRx crops and turns *after* its steps (D-56, D-58),
so its steps already see the whole photo, which is the very space masks
are kept in: the server renders them as they are.

**What makes it harder.** The stage shows the finished picture: turned,
tilted and cropped. A finger on the screen has to land on the photo
beneath all that (question 3).

## How it runs (technical; my call unless you object)

- The two refusals go; a photoRx tool's step renders its mask with
  `Mask::render` at the raster's size and blends through it, as glitchRx's
  steps do. Preview, zoom patches and export all run the same code, so
  what shows is what exports.
- photoRx's server gains glitchRx's overlay endpoint, the mask rendered
  at preview size and passed through the same frame and crop as the
  picture, so it lies exactly on it.
- The copied components keep glitchRx's code and comments; cuts and
  changes are marked `photoRx:` as before (D-50), so a later shared
  package (roadmap 0.8.0, "the shared UI package") can diff them.
- Tests: a masked step changes only where its mask is; a mask lands on
  the same place in a preview and in the export; a setlist with masks
  written by glitchRx 0.7.0 reads in photoRx and back unchanged.

## Questions for Phil

### 1. How a mask relates to a step

- **A. As glitchRx: a mask belongs to a step.** Add a step (say,
  Exposure), set it, then mask it in its card. A second adjustment on the
  same area is a second step with the mask copied across (glitchRx's
  copy and paste of mask parts). Costs nothing new; the two apps work
  alike; the file format already says this.
- **B. As Lightroom: masks first.** A Masks list of its own, each mask
  holding several adjustments. Familiar from Lightroom, but a new model
  in neither app's engine, a new screen, and photoRx would mask
  differently from glitchRx.

**Recommendation: A.** It is what "the two apps mask the same way" means,
and it is free.

### 2. Which shapes come across, and when

- **A. All six at once:** brush, linear gradient, radial, rectangle, pen,
  brightness range.
- **B. In two slices:** brush, gradient and radial first (most photo
  masks), then rectangle, pen and brightness range a slice later, each
  shown to you between.

**Recommendation: B** for the order of work, with all six in 0.8.0: the
first slice is usable sooner and you can try it while the rest comes.

### 3. Painting on a turned, tilted or cropped photo

The stage shows the finished picture; masks live on the photo beneath.

```text
 A. Paint on what you see             B. See the whole photo while masking
 +----------------------------+       +----------------------------+
 |   ______________           |       | ########################## |
 |  /   (cropped,  /          |       | #  the photo, untilted,  # |
 | /  turned photo/  <- brush |       | #  uncropped, as on the  # |
 |/______________/    lands   |       | #  crop screen           # |
 |                    here    |       | ########################## |
 +----------------------------+       +----------------------------+
 the painter maps each point back     nothing to map; the picture jumps
 through crop, turn and tilt          to the whole photo on entering a
                                      mask and back on leaving it
```

- **A. Paint on what you see.** The painter maps every point and handle
  back through the crop, turn and tilts (the same homography photoRx
  already computes, mirrored in the browser), and the overlay comes
  through them. Like glitchRx, which paints on its cropped picture.
  Medium cost; under strong perspective a brush's circle lands on the
  photo slightly stretched, as it would in any editor.
- **B. The whole photo while masking**, as the crop screen shows it.
  Cheapest, but the picture jumps on entering and leaving a mask, and a
  mask is painted on a different view from the one it is judged in.

**Recommendation: A.** Masking is judged in place; a jump on every mask
would wear quickly.

### 4. What 0.8.0 holds

The roadmap's 0.8.0 is masks, Open in glitchRx and back, the shared
crates and UI package, and choosing which app to edit in.

- **A. 0.8.0 is masks alone;** the rest moves to 0.9.0 (organizing moves
  to 0.10.0, and so on). Masks ship as soon as they are done.
- **B. All of it in 0.8.0,** as planned. Masks wait for the rest, and
  Open in glitchRx needs a glitchRx release timed with it.

**Recommendation: A.** You want masks soon, and the rest needs glitchRx
sessions in step with this one.

### 5. Copy now, or share first

- **A. Copy glitchRx's mask code into photoRx now**, marked `photoRx:`
  as the rest of the editor was (D-50). The shared UI package stays on
  the roadmap, for a glitchRx release.
- **B. Make the shared UI package first,** then masks from it. No second
  copy, but it changes glitchRx's code (D-45 keeps it untouched during
  photoRx's work) and delays masks by a release on each side.

**Recommendation: A.** The copy is two thousand lines whose behavior is
already settled; sharing it is easier once both copies exist and can be
diffed.

## States to cover

Empty (a step with no mask: shows everywhere), loading (the overlay
while it renders: the last one stays until the new one lands, as
glitchRx does), error (a mask from a newer setlist: the step says so);
on and off (the venetian mask), the overlay shown and hidden (the apple);
one part and many (multi-select, copy, cut, paste); phone and desktop;
touch, mouse and keyboard (glitchRx's keys); light and dark themes (the
overlay is the same red on photoRx's grey surround); hold for the
original while a mask is open (shows the original; painting waits).

## Slices

1. **Masks render.** The refusals go, the runner masks photoRx's steps,
   the overlay endpoint, tests. A mask written by hand (or by glitchRx)
   shows in photoRx.
2. **Painting: brush, pen, brightness range.** The step card's mask
   list, the venetian mask and the apple, the painter in the stage with
   question 3's answer, phone and desktop.
3. **Gradient, radial, rectangle,** copy and paste between steps.
4. **Docs and the note to glitchRx:** SPEC, CHANGELOG, VOCAB, and what
   glitchRx needs to know when it takes up the shared UI package.

## Risks

- **The stage's gestures.** photoRx's stage was copied from glitchRx
  without masks and then gained hold-for-original, the raw loupe and
  zoom patches. Putting the painter back means one finger paints while a
  mask is open, and every other gesture has to keep working. glitchRx
  has solved the same conflict; the work is in merging, not deciding.
- **16 bits.** glitchRx masks its 16-bit photos already (0.6.0), so the
  engine is ready; photoRx's own tools are tested at 16 bits with masks
  in slice 1.
- **Speed.** A mask is rendered per step per preview; a long brush on a
  48 MP export is the slow case. glitchRx's figures apply; slice 1
  measures photoRx's.
