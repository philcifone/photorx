# The editor, from glitchRx

Edit mode's page is glitchRx's editor, copied (SPEC D-50): its step cards,
fields, list editing, tool rail and add tab, and the parts of its store
they use.

- **Source:** glitchRx (`~/coding/glitcharaxia`), branch `original-effects`,
  commit `ec60229`: `web/src/components/` and `web/src/lib/`, and the
  control styles of `web/src/app.css` (here `editor.css`, scoped to the
  editor).
- **What changed:** every change is marked `photoRx:` in the file. In
  short: masks, pulls and presets are cut (masks come in 0.8.0);
  glitchRx's sample settings, placement and seeds are cut (glitch tools);
"jams" are "steps" and tools show their plain names. The crop screen
  (`components/CropTool.svelte`, `lib/canvas.ts`) and the Canvas card that
  opens it (`components/PhotoTools.svelte`, crop alone) are glitchRx
  0.5.0's, without the Photo | Result row: photoRx always frames the result
  (D-56).
- **The store** (`lib/app.svelte.ts`) is glitchRx's `App`, cut to the
  members these components call, with photoRx's photo loading, preview
  and saving in place of glitchRx's documents.
- **Export** (D-53): `ExportDialog.svelte` (cut to Download and Save in
  a folder, each cut marked), `SaveViewer.svelte` and `TakenDialog.svelte`
  as they are, `lib/exportprefs.ts`, and the store's Export section. The
  export pill over the photo is glitchRx's from its `Preview.svelte`, in
  photoRx's `components/Editor.svelte`. The server's `edit/jobs.rs` and
  `edit/downloads.rs` are glitchRx 0.4.2's.
- **photoRx's tool groups** (D-52, D-55): `lib/palette.ts` and
  `lib/icons.ts` add Light, Color and Geometry, take groups from the
  server rather than glitchRx's shelves, and list photoRx's own tools
  (exposure, white balance, sharpen); each change is marked.
- **Not copied:** `api.ts` (photoRx's own calls, in glitchRx's shapes) and
  `EditKeys.svelte` (photoRx's top-bar keys).
- **The server side** is `crates/photorx/src/edit/dto.rs`, copied from
  glitchRx 0.4.2's `crates/glitchrx-serve/src/dto.rs`.

To bring in a later glitchRx change, diff the glitchRx file against its
version at `ec60229` and apply the difference here, keeping the
`photoRx:` cuts. These files move to a package shared with glitchRx in a
later glitchRx release (D-48); until then, glitchRx is not changed for
photoRx's sake (D-45).
