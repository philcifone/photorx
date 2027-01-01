# Brief: Layouts (0.21.0)

Size: big. A new view, a new table (schema 9), a new export. The mockup in
`docs/options/layouts/` is how it should look and work: option A of each question, with
the changes Phil asked for already in it. After playing with it came a second round,
`docs/options/strip/`: one tool, Layout, and the strip.

**Problem.** A card or a page of photos has to be made inside one photo's edit. It
takes one photo, the paper follows that photo's shape, and the photo then looks like a
card in the library.

**Moment of use.** Photos are finished. On the phone or the desktop, making a birth
announcement (5x7, one photo, words, a border) or a page of five (8x10).

**Done looks like.** Pick photos from any folder, choose a page size, arrange them with
words and shapes, and export a PDF or a picture. The
layout opens again later, as it was left.

**Must keep.** The grid, the photo view and the editor as they are, and a long press to
select. Edits with a canvas from before still draw it. Library files are never changed.

**Out of scope.** Collections (ROADMAP; the tray is made so they can use it). Gradient
words, flipped masks, and flips or turned text in an edit. Tabs. Photos from two separate
libraries on one page. Opening a layout on another computer. The app's messages (parked,
ROADMAP).

**Reversible?** The screens, yes. The table can change by migration. No new file format,
which would have to open forever; one can come later.

## How it works

- **One tool, Layout, in place of the Canvas tab.** A photo's border and words are a
  layout's, and the photo stays clean. Two ways in: the Layout key among the editor's Canvas
  keys or in the green tab's drawer, for one photo (its sizes begin with Fit the photo: a page
  of the photo's own pixels), and the same drawer for what is on the strip. A canvas made before becomes a layout
  when the Layout key is pressed.
- **The strip is what selecting is.** A long press or a second photo (Ctrl, Shift, a drag)
  takes it out; what is on it wears the ring, in its label's color. It keeps photos from any
  folder. X puts it away with what is on it. The film key, in the middle of the top bar,
  shows it or hides it, there while it is out
  or holds any, everywhere but in the editor. Over a photo or the folders, which have no grid,
  it shows the strip's photos, and pressed again over a photo goes back to that one. None and All are about what is in view only. The trash can, there from
  the fourth photo, empties it: its question takes itself back after a few seconds.
- **The grid is for looking and gathering; the next screen for culling.** The strip's green arrow
  goes through its photos one by one, with the strip under the photo. A hold marks several,
  and the keys then work on those. Keywords and Export are among those keys.
- **There is one strip, used in three places** (`FilmStrip.svelte`). What is in hand has the
  outline and a red trash can at its top left, which takes it off. A hold, or Ctrl or Shift with a click,
  marks several, and a trash can after the last photo takes those off, asking first. A tap is
  each place's own: in the grid it is only the outline, under a photo it shows that photo, on a
  layout it puts it on the page. So are the marks on a photo, and the green key at the end, which a layout's has not. Under
  a photo each shows its flag, stars and label, and with none left it is the grid again. Off a
  layout's strip is off its page too, one change that Undo takes back, and an empty strip stays:
  the page may have words.
- **The green tab is where to go with what is chosen:** one photo goes straight to Edit, which
  has a Layout key; the strip's pull a drawer down: Edit, Layout and Export. Where there is nothing to edit it stays there, off: on the Layouts page, and while
  photos are picked for a layout, which the green check in the strip then adds.
- **A layout's page is laid out as the edit page.** On a phone what is on the page is a sheet
  with the same handle: up, down, or away for the page alone; with the strip out it stops
  lower, so the page stays in view. On a desktop its width is dragged. The film key puts the
  strip away for more room, and is remembered on the device.
- **What goes on the page comes from the add tab**, the edit page's own, with one column:
  Photo, Rectangle, Ellipse, Loop, Line and Text. Photo goes to the grid to pick some, which
  come back on the strip and on the page, one change for Undo. A tap on the page puts a chosen
  shape away again.
- **Canvas is the first card**, one well of keys for the whole page: its size, its background,
  Crop and the magnifier. The first two open in the layers' place, where the same key is a
  check that goes back, as do Escape and picking something on the page. The size's has the
  name; the two sides, by an across-and-up mark, typed in inches or centimeters; a menu of
  standard sizes, those of the unit (Custom size when it is none of them); portrait or
  landscape; DPI, with the pixels it makes; bleed; Arrange; and Delete. The unit is remembered
  on the device, and is the one sizes are said in everywhere; a page is kept in inches.
- **Crop and the magnifier.** The magnifier goes to
  100%, one dot of the page to a pixel of the screen, and back; held, it brings the lens. Crop
  is the edit page's crop screen without its tilts and turns: the page becomes that part, what
  is on it stays as large as it was, and what then lies past the edge is kept. A photo's own
  Crop is in its card.
- **A photo in hand on the page has a red trash can at its corner:** off the page, still in
  the strip. The strip's own takes it off both.
- **Every photo goes on the page at one size**, its long side 60% of the page's short one, each a
  little further on than the last. Moving and sizing them is the user's.
- **A photo in the layout's strip is held before it is dragged** by a finger, or it scrolls the
  strip. A mouse drags at once. It comes up from its own place, grows to the size it will have as
  it reaches the page, and let go beside it goes back. Held and let go, it is marked.
- **A thing can be dragged right off the page**, and then lies beside it, faint and in a
  frame, not in what is exported. Enough of it to take hold of never leaves the view, on a
  smaller screen either. What a crop of the page left outside lies there too.
- **What is on the page is a list of layers, as the steps are:** the same heading, Layout (fold all,
  Edit mode, and the gap in its line while pictures are made), numbered cards with an LED, and in Edit mode rows to select, drag, duplicate and
  remove. A card held opens Edit mode with it lifted. No groups and no smush. Switches on this page are LEDs too.
- **The way in is one page, Layouts:** the ones the photo is on, as cards, then New layout,
  which unfolds to a name, the sheets drawn to scale, the fields and Create. A sheet chosen is
  outlined and fills the fields; the fields are what is made, so any other size is typed there.
- **Layouts lie under their photos in the grid**, with a label of their own at the top left,
  as a RAW and its JPEG have one at the top right. Both can be open. A layout can go on the
  strip, and so on another layout, as a picture that follows it; never on itself.
- **The page says how large a photo prints**: 100% is one of its pixels to a dot. Over that
  it is yellow, with the DPI it really gets. "2 of 3" says which of its places this is.
- **In the layout's strip** a page on a photo says it is on the page: green while it shows,
  gray while it is hidden. A first tap adds it, later ones go from one place to the next.
- **The page has a fixed size and the photos go onto it.** In an edit it is the other
  way round: the canvas is measured from the photo. A border in a layout lies inside
  the page, so a 5x7 stays a 5x7.
- **A photo has one edit, the library's.** A layout shows it as it is now, and Edit on a
  layout opens it: changed in one place it is changed in the other. A layout keeps nothing
  of its own about the photo but how it lies on the page. Files already exported stay as
  they were. Another version of a photo is another photo.
- **Each photo is rendered once** and only that picture moves on the page. A photo can
  be there twice (two wallets).
- **A photo arrives whole.** It can be cropped to a frame, or cut out with the mask
  tools. Photos, words and shapes can be turned; photos can be flipped, left to right
  and top to bottom. Its card has small square keys in a well (Edit, Crop, Cut, and the two
  flips), then Size, Turn and Opacity as sliders; a shape has those
  three as well, words their own Size, and a line no Size. A small key takes a crop off while Crop is on, and a
  cutout while Cut is.
- **One fill tool, for whatever has a color:** the background, words, a shape's inside and
  its border. Color, or Gradient: two colors, Direction, Length (how far the change takes)
  and Middle (where it is). A shape's inside and its border can be None, but not both. The background is a fill of the page, not a shape under it.
  It can be None too: the page is clear, shown as gray squares, in a PNG or TIFF, and white in a
  PDF or JPEG, on paper, and as a picture on another layout.
- **A new layout starts with an empty page**; a photo that comes alone lies on it already.
- **Page sizes** are sheets to scale, US ones in inches and European ones in centimeters, and
  any other typed. Dots per inch is asked there, starting
  from a default in Settings (300).
- **Arrange**, at the foot of the page's settings, lays the photos out in even rows;
  again for the next way.
- **Changing the page's size** scales everything by one factor to fit and centers it.
  Nothing is stretched or cut; the room left over is background. Exporting at another
  size (Export's Size, for that file alone, every page of a PDF alike) does the same, so an
  8x10 exported as 5x7 is really 5x7, the way round the page is.
- **Bleed**, a switch, off: 1/8 inch more on each side, crop marks, and photos that
  touch the edge continue past it.
- **Export**: PDF, JPEG, PNG or TIFF, to `layouts/` in the export folder, made at first
  use. The PDF's pages are listed, each moved up or down or taken out; Add a layout puts
  others among them (a front and a back). **Several at once** go through the grid's Export,
  the one place for a PDF: with layouts on the strip, Export in the green tab's drawer makes
  each a page of its own size, among the photos, in the strip's order. Both windows have the
  same list, and the server makes both the same way, so a layout in a `.phrx` would be one
  more kind of page there.
- **Found again** under its photos; with the filter's Layouts key, which shows them in the grid
  after a blank one that starts another (those of the folder, or in All photos all); and in
  the Layouts page of a photo that is on some, before New layout. The `layouts/` folder is an ordinary folder: if the export folder is inside the library, the index finds
  the exported pictures, and they take stars, flags and labels like any photo. Edit layout
  on one opens its layout. The grid can't show a PDF, so exporting one can also save a JPEG
  beside it (an LED key, on).
- **Save the photos as projects too**, a switch with its size: a `.phrx` of each photo in
  `layouts/NAME/`. If an original goes missing, the layout uses it. Not plain copies: a
  copy has its original's fingerprint, so if the original were deleted the index would
  take the copy for it, moved, and give it the stars and the edit. WebP, AVIF, BMP and
  PSD cannot go into a `.phrx`, and the switch says so.
- **A missing photo** keeps its place, with the last small picture if the cache has it.
  Export names what it needs.

## Behind it

- Table `layouts`: a row each, with its name, page size, background and a list from the
  bottom up, and the path of each picture exported from it. A photo in the list has its
  number in the index (which follows moved files), or is another layout, its steps, frame, cutout and place. Saved as edits are: at every change, and
  replaced only by someone who has read it.
- Forgetting a library must write its layouts into the marks file (a new version of it).
- Photos can carry different color profiles, so each is converted to sRGB on the page
  (`moxcms`, already used).
- The PDF grows from the contact sheet's writer (`sheet/`), which embeds JPEGs with
  their profile; scanRx's `pdf.rs` is the model for a page as large as its picture.
- **glitchRx: nothing.** The engine's `Drawn::draw` and `Lettering::draw` draw words and
  shapes in white on black, which photoRx uses as a stencil and pours the fill through.
  Checked against the engine's own colors: within 1 of 255. A mask gives a cutout's edge.
  Turning words on a page is photoRx's.
- **The fill tool is a piece in `rx-ui`** (`FillCard`), taken out of `ShapeCard`, which then
  uses it. Length and Middle, and gradients for words, stay off in an edit: a setlist cannot
  hold them, and that would be glitchRx's change.

## States to draw

No layouts yet; an empty page; one photo and thirty; a photo gone, and its drive gone;
long names; a page wider than it is tall, on a phone; the steps of a photo this build
cannot read; a print too large for its pixels.

## Slices

1. The switch key and the fill tool (`rx-ui`).
2. The table, its API, and drawing a page. Tests: old data folders open, a moved photo
   stays on its page, a page renders the same twice.
3. The tray and the shelf. 4. The page. 5. Export, PDF, bleed, projects, Edit layout.
