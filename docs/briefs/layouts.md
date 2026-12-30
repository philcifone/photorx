# Brief: Layouts, and one look for each kind of message (0.21.0)

Size: big. A new view, a new table (schema 9), a new export. The options are in
`docs/options/layouts/` and `docs/options/messages/`; nothing in the first is built
until Phil has picked.

**Problem.** A card or a page of photos has to be made inside one photo's edit. It
takes one photo, the paper follows that photo's shape, and the photo then looks like a
card in the library.

**Moment of use.** Photos are finished. On the phone or the desktop, making a birth
announcement (5x7, one photo, words, a border) or a page of five (8x10).

**Done looks like.** Pick photos from any folder, choose a page size, arrange them with
words and shapes, and export a PDF or a picture. No photo's own edit has changed. The
layout opens again later, as it was left.

**Must keep.** The grid, the photo view and the editor as they are; an edit's canvas,
which still puts a border and words around one photo. Library files are never changed.

**Out of scope.** Collections (ROADMAP; the tray is made so they can use it). Text with
a gradient of its own, flipped masks, and flips or turned text in an edit. Tabs.
Photos from two separate libraries on one page. Opening a layout on another computer.

**Reversible?** The screens, yes. The table can change by migration. No new file format,
which would have to open forever; one can come later.

## How it works

- **The page has a fixed size and the photos go onto it.** In an edit it is the other
  way round: the canvas is measured from the photo. A border in a layout lies inside
  the page, so a 5x7 stays a 5x7.
- **A layout keeps its own copy of each photo's steps**, taken when it is added. The
  editor opens on that copy. When the photo's edit in the library changes, the layout
  says so and Update takes the new one; until then nothing on the page changes.
- **Each photo is rendered once** and only that picture moves on the page. A photo can
  be there twice (two wallets).
- **A photo arrives whole.** It can be cropped to a frame, or cut out with the mask
  tools. Photos, words and shapes can be turned; photos can be flipped.
- **Background** is Shape's own fill card: a color, or a gradient with its far color and
  direction. It is drawn as a rectangle the size of the page, under everything, which
  the engine does already. An edit's Canvas tab gets the same card.
- **Changing the page's size** scales everything by one factor to fit and centers it.
  Nothing is stretched or cut; the room left over is background. Exporting at another
  size does the same, so an 8x10 exported as 5x7 is really 5x7.
- **Bleed**, a switch, off: 1/8 inch more on each side, crop marks, and photos that
  touch the edge continue past it.
- **Export**: PDF, JPEG, PNG or TIFF, to `layouts/` in the export folder, made at first
  use. A plus adds other layouts as pages of the PDF (a front and a back).
- **Save the photos as projects too**, a switch with its size: a `.phrx` of each photo in
  `layouts/NAME/`. If an original goes missing, the layout uses it. Not plain copies: a
  copy has its original's fingerprint, so if the original were deleted the index would
  take the copy for it, moved, and give it the stars and the edit. WebP, AVIF, BMP and
  PSD cannot go into a `.phrx`, and the switch says so.
- **A missing photo** keeps its place, with the last small picture if the cache has it.
  Export names what it needs.

## Behind it

- Table `layouts`: a row each, with its name, page size, background and a list from the
  bottom up. A photo in the list has its number in the index (which follows moved
  files), its steps, frame, cutout and place. Saved as edits are: at every change, and
  replaced only by someone who has read it.
- Forgetting a library must write its layouts into the marks file (a new version of it).
- Photos can carry different color profiles, so each is converted to sRGB on the page
  (`moxcms`, already used).
- The PDF grows from the contact sheet's writer (`sheet/`), which embeds JPEGs with
  their profile; scanRx's `pdf.rs` is the model for a page as large as its picture.
- **glitchRx: nothing.** `Drawn::draw` and `Lettering::draw` draw on any pixels, and a
  mask gives a cutout's edge. Turning words on a page is photoRx's.

Letters with a gradient need no feature: a gradient Shape step with a Letters mask makes
them today (tried in the engine).

## Messages

Six kinds, one template each: passing news, please wait, something you should know, a
question, a refusal in a window, nothing to show. Today they have 28 looks between them.
What the overview turned up, fixed along with the templates whatever is picked:

- "Not saved" explains itself only in a tooltip, which a phone never shows.
- Settings puts its error at the top, out of sight once scrolled.
- A failed undo or save goes away by itself after 12 seconds.
- The sign-in page says nothing when the token is wrong.

## States to draw

No layouts yet; an empty page; one photo and thirty; a photo gone, and its drive gone;
long names; a page wider than it is tall, on a phone; the steps of a photo this build
cannot read; a print too large for its pixels.

## Slices

1. The switch key (`rx-ui`), and the message templates.
2. The fill card for Background, in the Canvas tab too.
3. The table, its API, and drawing a page. Tests: old data folders open, a moved photo
   stays on its page, a page renders the same twice.
4. The tray and the shelf. 5. The page. 6. Export, PDF, bleed, projects.
