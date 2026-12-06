# Brief: export and corrections (0.13.0)

Phil, 2026-12-06: "Build yourself a brief for both 0.12.0 and 0.13.0, then
follow them end to end." The roadmap's 0.13.0 (Phil, 2026-12-05): export
lists and a contact sheet, plus the photo-nerd corrections moved up from
"Pending beta feedback". Calls here are Claude's, for Phil to change.
New tool ids and file formats are the hard-to-undo parts; they are named
below so Phil can veto them before release.

**Update, 2026-12-06 (Phil):** exports paused. Decisions 5 and 6 (XMP
sidecars, lists, the contact sheet) move to 0.14.0, as written here;
0.13.0 ships decisions 1 to 4 (SPEC D-70).

Size: big (seven parts), built in slices on branch
`export-and-corrections`, stacked on `site`.

## What exists

- Steps are rx-develop tools (`crates/rx-develop`): numbers as sliders,
  curves as `IN:OUT` text; the server prepares and runs them; the editor
  (glitchRx's, vendored) lists them by group (Light, Color, EQ, Pixel).
- The frame (crop, straighten, perspective) is one warp applied to the
  finished picture (D-56), set on the crop screen.
- Export of the photos in view copies originals and sidecars (SPEC 9);
  edited photos carry XMP (D-66). SPEC 9 already plans XMP sidecars into
  the data folder and CSV/JSON manifests.

## Decided

1. **Vignette** (Light group) and **Grain** (Pixel group): new steps.
   Vignette: amount (-100 darker corners to 100 lighter), midpoint,
   roundness, feather; worked out in linear light from the picture's
   centre, so it follows the crop as the other steps do (the frame is
   applied after). Grain: amount, size, roughness; film-like, made from
   seeded noise (the same grain every render, so a preview and an export
   agree), stronger in the midtones than in black and white, monochrome.
2. **Lens corrections: one Lens step** (Pixel group) with **From the
   camera** and **by hand**:
   - By hand: Distortion (barrel / pincushion), Vignetting (brighten or
     darken the corners the lens darkened), and Fringes red/cyan and
     blue/yellow (lateral chromatic aberration: the red and blue planes
     scaled about the centre).
   - From the camera: the correction the camera maker stored in the file,
     where there is one: **Fujifilm RAF** (its GeometricDistortion,
     ChromaticAberration and Vignetting params, nine knots across the
     frame) and **DNG** (the standard WarpRectilinear and
     FixVignetteRadial opcodes, iPhone ProRAW and others). Read by
     photoRx, no database, no network. Canon CR2 keeps its corrections in
     undocumented maker notes: by hand only for now; lensfun's database
     (a few MB, its own license) is left for later, if wanted.
   - The step is placed first in the list when added (corrections belong
     before anything else), and the hand settings add to the camera's.
3. **Spot healing and cloning: one Retouch step** (Pixel group). Tap or
   click the photo to place a spot; photoRx chooses a source nearby whose
   surroundings match best; drag either circle to move it, a handle to
   size it. Each spot is **Heal** (the source's texture, blended into the
   spot's own light and color, which hides dust) or **Clone** (the source
   as it is). Spots are stored in the step as text (`spots`), as
   fractions of the picture, so they keep their place at any size.
   The tool kind is new to rx-develop: a text setting (`TextInfo`), not
   a slider or a curve.
4. **Perspective by drawn lines (guided upright)**, on the crop screen's
   Perspective mode: **Draw lines**, then draw two to four lines along
   edges that should be vertical or horizontal (each line is judged by
   its slope: steep is vertical). photoRx works out the turn and the two
   tilts that make them so (least squares over the same warp, D-56) and
   sets the dials; the dials still fine-tune after. The lines are a tool,
   not saved.
5. **XMP sidecars, CSV and JSON lists**, from the export of the photos in
   view (SPEC 9 as planned): Export's sheet gains **What to export**:
   Photos (as now), XMP sidecars, A list (CSV or JSON), A contact sheet.
   - XMP sidecars go to `<data>/xmp/`, mirroring the library, never next to
     the photos; the sheet says where and gives the `rsync` line to put
     them beside the photos by hand. Fields as SPEC 9's table, flags and
     stars and labels included, `photorx:Version` 1.
   - Lists download: one row per photo, path, decisions, title, caption,
     keywords, camera, lens, date and exposure. Versioned (`photorx_list`
     1 in JSON; CSV columns fixed and documented).
6. **Contact sheet: a PDF**, written in Rust by photoRx itself (no
   library, no system tools): columns and rows per page, page size (Letter
   or A4, portrait or landscape), margin, file names under each photo (on
   or off), and a heading (default: the folder's name and the date;
   custom text, or none). Each photo is its grid-size preview, as a JPEG
   inside the PDF, so a 200-photo sheet stays small. Downloads.
7. **Name check before release** (Phil's to veto): step ids `vignette`,
   `grain`, `lens`, `retouch`; names Vignette, Grain, Lens, Retouch; the
   list formats above.

## Must keep

- Library files never change (XMP sidecars go to the data folder).
- A step renders the same in preview and export at any size.
- Old edits open unchanged: the new tools are new steps only.

## Out of scope

- lensfun's database; CR2 automatic corrections.
- Content-aware fill beyond healing spots; removing larger objects.
- Printing (postponed, D-12 roadmap).

## Slices

1. Vignette and Grain.
2. Lens: by hand, then from the camera (RAF, DNG).
3. Retouch: the engine, then the spots on the photo.
4. Guided upright.
5. XMP sidecars, CSV and JSON lists.
6. Contact sheet PDF.
7. Docs (SPEC D-70, VOCAB, CHANGELOG, ROADMAP, site docs, screenshots).

## Reversibility

Tool ids and the list formats are kept forever once released; everything
else is screen layout.
