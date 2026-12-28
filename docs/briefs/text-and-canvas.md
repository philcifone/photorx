# Brief: text and canvas (0.19.0, phase 6)

Size: big feature, for both apps. What is planned: ROADMAP, "Text" and "Canvas".
Options rounds: `docs/options/text-canvas/`, `index.html` and `round2.html` (serve
`docs/options`).

**Problem.** Words and a border mean leaving photoRx for another program, on a
flat copy that no longer follows the edit.

**Moment of use.** The photo is done. On the phone: a border for a post, a line
of text on it. At the desk: a print of a given size, with a caption or a title.

**Done looks like.** The frame drags out past the photo and says its size in
inches. Words and shapes go on, stay editable, and export with the photo.

**Must keep.**

- Old edits open and render the same.
- A crop inside the photo works as it does now.
- The tools that draw masks draw the shapes; no second set.
- A project looks the same later: its fonts do not change under it.

**Out of scope.** Text effects (shadow, outline, on a curve). Templates. Several
photos on a canvas. Print sizes as a sheet of paper (ROADMAP, further down).

**Reversible?** The screens, yes. Which list text and shapes are saved in, the
Markdown that is read, and the fonts offered, no.

## What belongs to what

The order an edit runs in: turn and tilt, crop, steps, then the canvas.

- **In the photo:** the Text step. It is one of the steps, so later ones change it
  (grain, black and white, a look), it can be masked, and it stops at the photo's edge.
- **On the canvas:** the border, shapes and text added from the Canvas tab. They come
  after every step, so no step touches them, and may lie anywhere, over the photo
  or under it.
- **Who asked decides**, as with masks: text added from the tool list is a step, text
  added from the Canvas tab is on the canvas. One card and one editor for both.

It is the one choice the saved format hangs on.

## Picked

- **Canvas size:** the crop frame pulled out past the photo, or a size typed. It is a
  mode: a Size key opens it, with only the numbers and ratios, an X to put the size back
  and Set to keep it. Closed, the frame has no handles and cannot be moved. Open, the
  photo can also be dragged around on the paper and pinched. With no border yet, it
  starts open.
- **The Size key** has an icon, not an LED: `.raised.glow.opens`, which glows once a size
  is set. Beside it, the size in words. Proposed icon: Lucide `frame`.
- **Tray:** a list with the photo as a row in it; a row above it is over the photo, below
  it under. The rows' switches are the app's LED keys.
- **Text card:** the text, then one row for the font. It shows cards of the categories;
  one tapped gives its fonts in the same row, with a key to go back. A font's tile is its
  name, set in the font, and nothing else: no sample words, as the photo shows them.
- **The photo through the letters:** letters are a kind of mask part, for any step. The
  text card has a color only: no Invert or Darken.
- **Markdown:** bold, italic, three headings, bulleted and numbered lists.
- **Fonts,** by category (the names can still change):

| Category | Fonts |
|---|---|
| Serif | Young Serif, EB Garamond, Libre Baskerville, Source Serif, Fraunces |
| Sans | Outfit, Inter, Work Sans |
| Poster | Anton, Bebas Neue, Archivo Black, Abril Fatface, Monoton |
| Hand | Permanent Marker, Caveat Brush |
| Typed | Courier Prime, Special Elite |
| Tech | Audiowide, VT323, Orbitron, Major Mono Display, Silkscreen |

## Assumed, unless Phil says otherwise

- **Straighten** goes into the Crop tab as its slider.
- **Crop inside the photo** stays with Crop. Canvas only goes outward from it.
- **Size, unlocked:** the pixels are the photo's and never resampled by the canvas.
  Typing an inch size changes the canvas; typing the dpi changes only the inches. The
  dpi is written into the exported file (JPEG, PNG, TIFF). A pinch on the photo keeps the paper's inches, so the
  dpi changes. Shapes and text keep their place on the photo.
- **Size, locked** (asked for by Phil): the inches and the dpi hold, and the pixels
  follow, so a 4 x 6 at 300 dpi saves as 1200 x 1800. The photo is shrunk with a print
  filter and the text and shapes drawn at the new size. Never enlarged: a photo with too
  few pixels keeps them and shows the dpi it gets. The control is a lock key beside the
  dpi: open to start with, closed by a paper size or by typed inches.
- **Inches or centimeters** is kept as the save format is (glitchRx: in the browser).
- **The page draws the canvas** and its text from outlines the server sends, so what is
  dragged follows the finger and previews never carry it. Export draws it in the engine.
- **Text wraps** at its box, and its size is a share of the photo, so a preview and an
  export match.
- **Loop, path and brush** shapes are what the mask tools draw; a gradient runs top to
  bottom, or along a line that can be turned.
- **Bold and italic** use the font's own files. A font with none stays as it is: never a
  smeared or slanted fake.
- **An unknown letter** falls back to Inter, as nothing should print as a box.

## Build order

glitchRx first: masks, setlists and their rendering are `glitchrx-core`'s. Until its
release is tagged, photoRx builds against the local copy with a Cargo `[patch]`, which
is never committed.

**In glitchRx, on a branch `text-canvas`:**

1. **`glitchrx-core/src/text.rs`:** the Markdown above, broken into lines in a box, set
   with `rustybuzz`, and given back as outlines. Positions are shares of the photo and
   the size a share of its longer side, as masks' are, so any render size has the same
   line breaks. f64 and basic operations only (its determinism rule). The font files and
   their licenses move into the core, and photoRx's contact sheet reads them from there.
2. **`mask::Shape::Text`:** a new kind of part, filled from those outlines. Counters (the
   hole in an O) stay open and overlapping letters stay solid, so fill by nonzero
   winding. It gets `Frame`, `Area`, feather, add and subtract as the other shapes do.
3. **The Text step:** an effect that fills the same outlines with a color, at 8 and 16
   bits, with its own effect version and golden hash.
4. **`[paper]` in the setlist, version 18** ("canvas" in the core is already the picture
   the steps run on; the screens say Canvas): four sides as shares of the finished
   picture's longer side, a background color, dpi, and a list of items in order, the
   photo one of them. An item is a shape (`mask::Shape`'s own) with a fill, gradient and
   border, or a text. Drawn last: after every step, the crop, `crop_result` and
   `scale_back`. `needed_version` gives 18 only to a setlist with a canvas or a text.
5. **dpi** written into JPEG, PNG and TIFF exports. (WebP, AVIF and DNG: none.)
6. **`rx-ui`:** the Canvas tab in `CropScreen` (Straighten moves into Crop), the tray, the
   text card with its font row, and Letters in `MaskAdd`.
7. **glitchRx's screens and server** on those, then its release and tag.

**Tests that must be there:** every old setlist in the test set renders byte for byte as
before and is written back in its old version; a text breaks its lines the same at
preview and full size; the masked part drawn for a zoomed `Area` equals the whole; a
canvas with no border changes nothing; 8 and 16 bits agree.

**Then in photoRx:** pin the tag; `edit/part.rs` (the zoomed render) and the thumbnails
learn the canvas; the `.phrx` version and its migration; the contact sheet on the core's
fonts; the screens from `rx-ui`.

## Fonts

- Ten are in the binary for the contact sheet, Regular only. Bold and italic need their
  own files, or the bold is a smear: up to 3 more for each font that has them,
  about 100 to 300 KB a file.
- A font file never changes once released; a newer cut is a new name in the list.
- All must be under the Open Font License or Apache 2.0, with the license beside them.

## The states

- A canvas with no border (the photo only) is no canvas: nothing is saved.
- The photo hidden while drawing under it: only while drawing, never in the export.
- An empty text is removed when it is left. A text box dragged out of view can be
  picked in the tray.
- A crop changed after the canvas is made: the border keeps its width.
- Phone: the keyboard up over the card, with the text box still in view.
