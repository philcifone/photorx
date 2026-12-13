# Brief: photoRx 0.15.3 with glitchRx 0.10.0

Written from glitchRx (2026-12-12) for a photoRx session to review with
Phil. A point release: no new features in edit mode, the pin moved
forward and two small fixes, so photoRx can ship alongside glitchRx 0.10.0.

## Order

1. glitchRx 0.10.0 is tagged and pushed (`v0.10.0`). Until then the tag
   does not exist to pin.
2. photoRx moves its pin and releases 0.15.3.

## In this release

### 1. Pin `glitchrx-core` to `v0.10.0` (from `v0.8.0`)

`crates/photorx/Cargo.toml`, then `cargo update -p glitchrx-core`.

- **Pictures do not change.** No glitchRx effect's `VERSION` moved
  between v0.8.0 and v0.10.0 (levels, curves, HSL, balance and invert
  render the same bytes), so existing edits look the same.
- **Nothing new appears in edit mode.** photoRx lists its tools by id
  (`edit/dto.rs`, `REGISTRY` lookups), so glitchRx's new effects
  (Compressor, Limiter, Vocoder) stay out.
- **Expected compile breaks:** `Step` gained `group: Option<usize>`, so
  the two `Step { .. }` literals need `group: None`:
  `edit/frame.rs` (the frame's steps) and `edit/dto.rs` (the step built
  from the GUI's DTO). Every `Recipe { .. }` in photoRx already spreads
  `..recipe.clone()` or `..Recipe::default()`, so its new fields
  (`pictures`, `sounds`, `layout`, `groups`, `smush` and the loaded ones)
  need nothing.
- The full list of API changes is glitchRx's CHANGELOG, 0.10.0 and
  0.9.x, under "For code using glitchrx-core".
- **Check:** a `.phrx` saved by 0.15.3 opens in 0.15.2 (a setlist's
  `version` is the lowest that reads it, so it should stay as it was when
  no new feature is used); the gate; a raw and a JPEG edit look the same
  before and after the bump.

### 2. The editor's export dialog closes with an X

As glitchRx 0.10.0 (Phil, 2026-12-12): a check reads as save, and
closing saves nothing. `web/src/editor/components/ExportDialog.svelte`,
the close button: lucide `x` in place of `check`, title and
`aria-label` "Close". The Settings and setlist dialogs keep their check:
their changes apply as they are made.

### 3. Projects with large originals

glitchRx 0.10.0 opens TIFFs up to its 200-megapixel cap (Phil,
2026-12-12: "I want to be able to open a 500mb tiff, at least"); before,
the tiff crate's default limit refused anything over 256 MB decoded. Its
projects (`.glrx`) now hold an original of up to 1 GB.

- photoRx's own decoding is fine: `media.rs` gives a decode 3 GB
  (`MAX_ALLOC`) with the same 200 MP cap.
- **`glrx.rs` reads a project's original up to 512 MB (`MAX_ORIGINAL`).**
  A glitchRx project of a bigger scan would be refused in the library.
  Raise it to 1 GB (`1 << 30`) to match glitchRx's
  `project::MAX_ORIGINAL`.
- If photoRx's export path decodes a TIFF with `glitchrx_core::codec`,
  the pin brings the new limit with it; nothing to do.

## Optional, a photoRx session's call

- **`glitchrx_core::exif` in place of `exif_out.rs`.** It is in the core
  since glitchRx 0.9.1 (camera info and Include location, the same
  behavior as photoRx 0.15.2). Already in photoRx's STATUS. Fine in a
  point release if the exported files come out byte for byte the same;
  otherwise leave it for later.

## Not in this release (a minor release, 0.16.0)

- **Groups and smush in edit mode.** The core already does both after
  this pin; photoRx needs the editor's UI (Edit mode's Group and Smush,
  the group panel, the smushed card, the smush line), copied from
  glitchRx's `web/src`, and `.phrx` must carry the smushed picture as
  `.glrx` carries `smushed.png`. The options round is
  `docs/options/2026-12-11-groups-and-smush.html`. The word is smush
  here too, unless it feels wrong in photoRx's GUI.
- When groups arrive: `edit/mod.rs` cuts a recipe before a step with
  `recipe.steps[..index]`; with groups that should be `Recipe::upto`, so
  a group cut in half does not blend.
- Weigh smush against photoRx's own prefix cache (`edit/part.rs`): the
  prefix already makes slider edits fast; smush mostly saves reopening
  and exporting, at the cost of a 16-bit picture (about 100 to 150 MB
  for 26 MP) in each `.phrx` that keeps one.
