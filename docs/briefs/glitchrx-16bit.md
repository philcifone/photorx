# Handoff: what photoRx needs from glitchRx's 16-bit release

For the glitchRx session that plans glitchRx 0.6 ("16-bit pictures",
`~/coding/glitcharaxia/docs/roadmap.md`). Written by the photoRx session
after photoRx 0.6.0 (edit mode), 2026-12-04. glitchRx owns the design;
this says what photoRx depends on, so the choices made there help it too.
photoRx's decisions behind this: SPEC D-45 (pin, never change glitchRx's
code for photoRx), D-48 (shared code, 16-bit, raw: the order), D-57
(`.phrx`), D-59 (the frame).

## How photoRx uses glitchrx-core today

- Pinned by tag: `glitchrx-core = { git = "...glitchrx.git", tag =
  "v0.5.0", default-features = false }` (no `fs` feature). photoRx moves
  the pin after a glitchRx release, a one-line change plus its own fixes.
- It decodes photos itself (`media.rs`: JPEG through turbojpeg, PNG, TIFF,
  WebP, AVIF, PSD, and the JPEG embedded in a RAF or CR2) into 8-bit RGB, wraps them as a
  `Raster`, and runs a setlist on it the way `Recipe::render` does, but
  with its own steps mixed in (`crates/photorx/src/edit/steps.rs`):
  glitchRx's prepared steps (`Prepared::apply(bytes, units, cancel)`) and
  photoRx's (`rx-develop`, its own crate) alternate on the same byte
  buffer. So photoRx uses the step-level API, not only `render`.
- It uses glitchRx's setlist reader and writer (`Recipe::from_toml`,
  `to_toml`), with photoRx's steps marked `owner = "photorx"` and taken
  out before the core reads the rest, plus a photoRx-only `[frame]` table
  (D-59), also taken out first. Today's setlists say `version = 10`,
  `encoding = "u8"`.
- It uses glitchRx's `[crop]` with `crop_result = true`, `mask::composite`
  for step opacity, `meta::remove_location` for projects, and glitchRx's
  encoders for every exported picture (`codec::encode_with(&raster,
  format, icc, settings)`: TIFF, PNG, JPEG, WebP, AVIF).
- The editor's web code is glitchRx's, copied (D-50), talking glitchRx's
  JSON (`edit/dto.rs`, from glitchRx 0.4.2).

## What photoRx needs from the 16-bit work

In order of importance.

1. **A wide raster photoRx can fill itself.** photoRx 0.7.0 decodes raw
   files (RAF, CR2, DNG) in floating point and wants to hand the steps
   16 bits per channel, not 8. So the wide raster's constructor must be
   public, with a documented layout (channel order, interleaving, and for
   16 bits, whether samples are native `u16` or bytes in a fixed order).
2. **The step-level API at 16 bits.** `Prepared::apply` (or its
   successor) running on a wide buffer, so photoRx can keep alternating
   glitchRx's steps with its own. The adjust effects photoRx offers
   (levels, curves, HSL, color balance, invert's color modes) gaining full
   precision is the main win for photos.
3. **Old setlists open and look the same.** An 8-bit setlist (every one
   photoRx has saved) must still open (photoRx's rule: versioned formats,
   old data always opens). If the same setlist renders a little
   differently at 16 bits (it will: smoother gradients, and the byte
   effects see different data), say how a setlist records its depth, so
   photoRx's thumbnail cache, `.phrx` projects and exports stay
   reproducible. photoRx copies whatever glitchRx decides.
4. **8 bits still available, where it matters.** photoRx renders small
   previews often (while a slider moves). If 16 bits is much slower,
   being able to preview at 8 and export at 16 helps, as long as the
   adjust steps look the same at both. For byte (glitch) effects the two
   would differ; glitchRx decides whether that is allowed. Measure, then
   decide; no need to build both if 16 bits is fast enough.
5. **16-bit TIFF and PNG out of `codec::encode_with`.** photoRx exports
   through it already, so a wide raster in and 16 bits out of the TIFF and
   PNG writers is all it needs (JPEG, WebP and AVIF can stay 8-bit). glitchRx's linear DNG
   export (planned alongside) and photoRx 0.7.0's "export a RAF as DNG"
   both rest on a TIFF writer with DNG tags: worth one writer, shared.
6. **A plain list of breaking changes** in glitchRx's CHANGELOG (type
   names, signatures), so moving photoRx's pin is mechanical. Keeping
   `Raster` (8-bit) as it is and adding a wide type beside it, or making
   it generic with the 8-bit form unchanged, is easiest for photoRx;
   glitchRx's call.

## What not to do

- Do not change photoRx's code or `rx-develop` (it lives in photoRx's
  workspace, `crates/rx-develop`). photoRx widens rx-develop's own tools
  when it moves the pin; they already work in floating point inside, so
  that is small.
- Do not take up `.phrx`, `[frame]`, masks or the shared web package in
  this release: those are the 0.8.0 handoff.
- 16 bits is not a prerequisite for photoRx 0.7.0 (D-48): raw highlight
  recovery happens in floating point before anything is cut to 8 bits.
  The 16-bit release makes the steps after it smoother; it can land
  before or after photoRx 0.7.0.

## Smaller things glitchRx can take any time

Independent of 16 bits, each small (photoRx ROADMAP, "To bring to
glitchRx"):

- **Open projects from the library** (Phil: "I'll update glitch to
  match"): photoRx shows `.glrx` and `.phrx` files in its grid with a
  label and opens them straight into the editor, the steps on the original
  inside (D-57). Read photoRx's `crates/photorx/src/glrx.rs` and SPEC
  D-57.
- **The crop screen's whole-pixel ratio fit and full-screen phone
  layout**, already in photoRx's copy of glitchRx's `CropTool`.
- **`CropTool`'s optional hooks** (D-58), harmless to glitchRx until it
  takes the geometry modes at 0.8.0.

## After glitchRx tags its release

Back in photoRx: move the pin to the new tag, adapt to any breaking
changes, run `just check`, then plan the widening of photoRx's own path
(decoders and rx-develop at 16 bits) with 0.7.0's raw work.
