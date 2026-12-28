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
  mode, on only while it is being set: off, the frame cannot be moved. On, the photo
  can also be dragged around on the paper and pinched.
- **Tray:** a list with the photo as a row in it; a row above it is over the photo, below
  it under. The rows' switches are the app's LED keys.
- **Text card:** the text, then fonts as tiles showing its first word, by category.
- **The photo through the letters:** letters are a kind of mask part, for any step. The
  text card has a color only: no Invert or Darken.
- **Markdown:** bold, italic, three headings, bulleted and numbered lists.
- **Fonts:** all of round one's but IBM Plex Sans (it stays for the contact sheet), and
  techy ones.

Open, in round two: how the size mode opens and closes, how the categories lie on the
card and their names, and which techy fonts.

## Assumed, unless Phil says otherwise

- **Straighten** goes into the Crop tab as its slider.
- **Crop inside the photo** stays with Crop. Canvas only goes outward from it.
- **Size:** the pixels are the photo's and never resampled by the canvas. Typing an
  inch size changes the canvas; typing the dpi changes only the inches. The dpi is
  written into the exported file. A pinch on the photo keeps the paper's inches, so the
  dpi changes. Shapes and text keep their place on the photo.
- **Inches or centimeters** is kept on the server, as the save format is.
- **Text wraps** at its box, and its size is a share of the photo, so a preview and an
  export match.
- **Loop, path and brush** shapes are what the mask tools draw; a gradient runs top to
  bottom, or along a line that can be turned.
- **An unknown letter** falls back to Inter, as nothing should print as a box.

## Where the code goes

- `glitchrx-core`: letters as a kind of mask part (masks are its), and the canvas in the setlist, since both apps save it. So glitchRx goes first,
  with a tag for photoRx to pin.
- `rx-ui`: the Canvas tab (in `CropScreen`), the tray, the text card.
- The layout of text (Markdown to lines of letters) is one Rust module, used by the
  step, the canvas and the mask part. photoRx's contact sheet has `rustybuzz` and
  the fonts already (`crates/photorx/src/sheet/`).
- The setlist gets a new version, and only an edit with a canvas is written in it, so
  every other edit still opens in the last release.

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
