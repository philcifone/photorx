# Editing

Press E, or the green **Edit** tab, to edit a photo. Edits are kept in
photoRx's data folder, never in the photo: the original stays exactly as
it was, and the grid shows the edited picture.

## Steps

An edit is a list of **steps**, run top to bottom, each working on the
result of the one before. Add one from the green tab at the panel's right
edge (on a desktop, rest the pointer on it): pick a group, then a tool. Every step
has an on/off switch, and its **Toolbox** holds its opacity and its mask.

Hold a step to rearrange the list: select several, drag to reorder, rename,
duplicate or remove. Drag one step onto another to group the two. Hold the photo (or press \\) to see the original.
Undo and redo are in the top bar.

In that mode, **Group** gathers the selected steps under one switch, one opacity
and one mask, blended as one; **Ungroup** lets them go. **Smush** presses
the steps at the top into one picture, so only the steps below re-render
while you work: handy below slow steps. Drag the smush line above the
cards to do the same, and **Unsmush** on the Smushed card brings the steps
back. A project can keep the smushed steps, or leave them out.

## Edit a photo more than one way

Under the photo, in the photo view, **Duplicate** (Ctrl+D) makes a **dupe**: one more
entry for the same photo, `DSCF0861-dupe_1`, that starts from the edit you have and then
goes its own way. It has its own stars, flag and keywords, can go on a layout, and
exports like any photo. No file is copied, so a dupe takes almost no room.

In the grid, hold a photo to start selecting, then press the copy key on the tab above the
film strip: it duplicates the photos you outlined on the strip, or all of them. On a
desktop, right-click a photo, or press Ctrl+D. You can also choose **Create a dupe** in Edit's Export, which keeps the photo
you are editing open.

In the grid, dupes fold into their photo; tap the copy badge at its bottom right to see
them. The copy key in the bar above the grid shows dupes only. To remove one, open
the bottom bar on it and press the trash can. The photo stays.

A photo on a layout shows the edit it has in your library, so changing that edit changes
the layout too. Duplicate the photo first if the layout should have an edit of its own.

## The tools

**Black & White**

- **Gray Mix**: turns a color photo gray, and you say how light each color
  comes out: up for lighter, down for darker, or take the pipette, press a
  color on the photo and drag. The keys are colored filters and films, and
  only move the dots: red darkens a blue sky, green lightens leaves.
- **Print**: a print's two controls. **Grade** is the paper's contrast, from
  0 (soft) to 5 (hard); 2 changes nothing. Under it, the eleven zones from
  black (0) to paper white (X), with V as middle gray: drag a dot up to
  lighten that zone, down to darken it. Or take the pipette, press a part of
  the photo and drag up or down. Each region moves as one, so its texture
  stays.
- **Toning**: a color for the shadows and one for the highlights, each with
  its strength, and **Balance** for where they meet. Black and white stay
  clean. **Paper** tints the sheet itself. The small prints at the bottom
  are toners: a tap moves the sliders, and you carry on from there.

Below the step that made a photo black and white, a color tool has nothing left
to change. Its card has a key for that, **Move above b&w step**: there it changes
how light each color comes out.

**Light**

- **Exposure**: brighter or darker, in stops.
- **Lighting**: highlights, shadows, whites and blacks, each on its own.
- **Levels**: the black point, white point and midtones, over the
  histogram, for RGB and for each of red, green and blue.
- **Curves**: reshape the tones: an RGB curve, then one each for red,
  green and blue, each tab keeping its own. The others' curves show
  faintly behind the one open.

**Color**

- **White balance**: warmer or cooler (temperature), greener or more
  magenta (tint).
- **Vibrance**: brings out muted colors and leaves strong ones and skin
  mostly alone; **Saturation**, beside it, moves every color alike.
- **HSL**: the hue, saturation and lightness of all colors (the rainbow
  dot) and of each color. Select several colors to change them together.
- **Color balance**: tint the shadows, midtones and highlights, each
  with its own values.
- **Channel mixer**: make each of red, green and blue from a mix of all
  three. Grays stay gray unless you set them free.

**EQ**: four curve tools, each across something different.

- **Zone EQ**: brighten or darken zone by zone, from deep shadow to white,
  after Ansel Adams' Zone System. Each region moves as one, so its texture
  stays.
- **Detail EQ**: what other apps call clarity and texture. Large shapes at
  the left, fine texture at the right: up brings that size of detail out,
  down softens it, without halos along strong edges.
- **Hue EQ**: change one color at a time: turn it toward its neighbors,
  make it more or less colorful, lighter or darker.
- **Neutrals EQ**: tint only the grays at each brightness: cool shadows and
  warm highlights, or a cast taken out of the whites.

A dot on a tab means that tab changes something.

**Fix**

- **Lens**: straightens lines a lens bends, brightens the corners it
  darkened, and closes the colored seams along edges toward the corners.
  On a Fujifilm raw, or a DNG that carries one, **Camera** applies the
  correction the camera stored in the file; the sliders add to it, on any
  photo. It goes to the top of the list, where corrections belong.
- **Retouch**: removes dust and small blemishes. Adding it starts placing
  spots: tap a speck and photoRx copies over it from a matching place
  nearby (the dashed circle). Drag on an empty place to draw a bigger
  spot; drag either circle to move it and its edge to size it. **Heal**
  keeps the spot's own light and color, **Clone** copies the source as it
  is. Delete removes the picked spot; **Done** or Escape finishes.
- **Sharpen and noise**: smooth grain while keeping edges, even out specks of
  color, and bring out
  fine detail. Zoom to 100% to judge it.
- **Dehaze**: takes away the haze over distant hills and skies; minus adds
  it, for a misty look.

**Effects**

- **Vignette**: darken the corners to draw the eye in, or lighten them.
  Midpoint, roundness and feather shape it; it follows your crop.
- **Grain**: film-like grain, strongest in the midtones. Amount, size and
  roughness; the same grain in the preview and the export.
- **Invert**: a negative, and six other ways to turn colors over.
- **Collage**: cut pieces out of the photo with the mask tools and place
  copies of them: move, size, turn or flip each one, and drag their tiles
  to say which lies on top. The original stays where it is.

**Text and shapes**

- **Text**: words on the photo, in one of 22 fonts, with a color, spacing and
  alignment. `**bold**`, `*italic*`, `#` headings and lists work. Drag it on the
  photo to move it.
- **Shape**: a rectangle or an ellipse, with a color or a gradient and a border.

The steps after them change them like the rest of the photo.

**Looks**

Groups of ordinary steps to start from, shown on your own photo. Hold one to see
it without adding it. The group's opacity is its strength. **Save as a look**, on
any group, keeps it for other photos.

## Crop, straighten, perspective

The crop key above the steps opens the crop screen: Free or a fixed shape
(Original, 1:1, 5:4, 16:9), **Straighten** to level a horizon, and
**Perspective** to stand up walls that lean. The two arrows at the right
turn the photo a quarter left or right, with the crop and masks. They belong to the photo, not
the step list, so moving the frame never changes a step.

In Perspective, **Draw lines** lets you trace along two or more edges that
should be straight up or level (a steep line counts as vertical). photoRx
sets the turn and both tilts to make them so; the sliders still fine-tune
after, and Cancel puts it all back.

## Canvas

The crop screen's third tab puts the finished picture on a canvas with a border,
in inches or centimeters: drag its sides, pick a ratio, or type the size. Locked,
the export is made at that many inches and dpi, and never enlarged. Text and shapes
can lie on it, over or under the photo. The list runs from the background to
what lies on top; drag text or a shape into the photo to have its steps change it, or
out of it to keep it clean.

## Masks

Any step can apply to part of the photo only. Add a mask from its Toolbox:
a brush, a pen path or a freehand loop, a gradient, an ellipse or a
rectangle, a range of brightness or of color, or letters. The mask has a screen of its
own, where its parts add to, take from or cross one another. Feather or
grow each part's edge, or let **Refine** settle it onto the photo's own
edges. **Paint in** places the step where you paint; **Paint out** keeps it
away. The mask shows as a color over the photo, in black and white, or as
the photo cut out on gray.

Every mask is kept in **Masks**, above the steps, by name, so several steps can
use the same one and a change to it shows in all of them.

## Zoom

The zoom key, Z, a double tap or a pinch zooms up to 800%. Zoomed in, the
part on screen is rendered at full resolution as you move the sliders.

## glitchRx

photoRx's editor is [glitchRx](https://glitchrx.app)'s, its sister app,
which edits photos with audio effects. glitchRx projects in your library
open in photoRx, and photoRx's projects use the same container.
