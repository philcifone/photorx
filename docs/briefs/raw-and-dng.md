# Brief: RAW and DNG (0.7.0)

Decided (Phil, 2026-12-04): SPEC D-60, the recommendations below with
two changes: old raw edits switch to the raw too (question 3, option B),
and the location is kept, in DNG exports and in projects (question 5).

Size: big feature (a new crate, a saved-format change, a new export
format), in both apps. SPEC 15.9, D-47, D-48. Written 2026-12-04, after
photoRx moved its glitchRx pin to v0.6.0 (16-bit pictures).

Phil's goal: "edit CR2, RAF and DNG files and export DNG, in both apps."
glitchRx's needs are in `~/coding/glitcharaxia/docs/briefs/photorx-raw.md`
and are answered point by point below ("What glitchRx gets").

**Problem.** An edit on a raw file today runs on the JPEG the camera
stored inside it. The edit gets none of the sensor's extra highlight and
shadow detail, it inherits the camera's look (on the X100V, the film
simulation), and a RAF's embedded JPEG is smaller than the sensor
(4416x2944 against 6240x4160). There is no way to write a DNG.

**Moment of use.** At the desk or on the phone, after culling: open a
picked RAF, pull back a blown sky or lift a dark corner, export it. Now
and then, export a RAF as DNG to hand to another app.

**Done looks like.**

- Opening a RAF, CR2 or DNG in edit mode develops the raw itself, at full
  size and 16 bits, and the steps run on that.
- A raw has a few development settings of its own (white balance, exposure,
  highlights) that work on the sensor data, before it is clipped.
- DNG is an export format: a RAF or CR2 becomes a raw DNG that darktable
  and Lightroom open, never written over the original.
- The grid and the loupe stay as fast as now (they keep showing the
  embedded JPEG until a photo is edited).
- glitchRx can take the crate and open the same raws in its own 0.7.0.

**Must keep.** The library is never written. Old edits look the same
(the versioned-formats rule). No network at runtime. Culling speed.
glitchRx's code untouched (D-45).

**Out of scope.** CR3, NEF, ARW and other cameras beyond what the decoder
gives for free (they may simply work; not tested or promised). Lens
correction, chromatic aberration, raw noise reduction, camera profiles
(DCP), film-simulation look-alikes. Editing the mosaic itself.

**Feel.** Lightroom's and darktable's "Basic" panel: a raw opens looking
natural, not flat, and the first few sliders are about the light.

**Reversible?** Partly not. The `[develop]` table and the setlist's
`depth` are saved formats. The crate's API becomes something glitchRx
pins. Choices of look and wording stay cheap.

## What the research found

Measured on this machine (Ryzen 7 7700X, 16 threads) with rawler 0.8.0,
in a throwaway program in the session scratchpad; none of it is in the
repository.

**The library.** 886 RAF (all X100V, X-Trans) and 63 CR2 (all Canon EOS
6D, Bayer). No DNGs yet. Every RAF says its film simulation (the one
checked: Classic Chrome).

**The decoder: rawler,** the library behind dnglab. LGPL-2.1, which GPL-3.0
allows (LGPL-2.1 section 3). Pure Rust, no C. Reads both cameras, their
white balance as shot, color matrices, crop and black and white levels.
LibRaw is not needed.

| 26 MP X100V RAF (compressed, 27 MB) | time |
|---|---|
| metadata (size, camera, orientation) | 41 ms |
| embedded JPEG | 51 ms |
| sensor data decoded | 110 ms |
| rawler's own develop, start to finish | 0.5 s |
| peak memory, decode and develop | about 0.9 GB |

The CR2 is a little faster (0.3 s to develop, 0.7 GB).

**rawler's own develop is too basic to use as is.** It demosaics X-Trans
with a bilinear method (soft: fine detail smears), clips highlights at
white, and has no tone curve, so pictures come out flat. It is fine for
dnglab's purpose (a quick look). The crate uses rawler to decode, and
does the developing itself.

**Demosaicing X-Trans.** rawler also has Markesteijn's method, the one
darktable and RawTherapee use for X-Trans, not yet wired into its
develop. Side by side at 100% (a jacket zipper and drawcord): bilinear is
visibly blurred; Markesteijn 1-pass is sharp with a faint maze pattern in
flat fabric; 3-pass is sharp and clean.

| Markesteijn on a 26 MP RAF | 16 threads | 4 threads | 1 thread |
|---|---|---|---|
| 1-pass | 0.6 s | 1.2 s | 4.2 s |
| 3-pass | 1.3 s | 2.8 s | 10.3 s |

Bayer (the CR2) uses rawler's PPG method: 50 ms.

So a full develop costs seconds on a small server. It must happen once
per photo and be kept, not repeated while a slider moves (see "How it
runs").

**DNG out.** rawler writes a raw DNG with the mosaic kept (X-Trans
included), lossless-compressed: 37 MB from a 34 MB RAF in 0.3 s, 19 MB
from the CR2. darktable opened both and developed them correctly (the
X-Trans DNG looked right). Embedding the original raw inside (so it can be
extracted again) doubles the size. Adobe's DNG validator does not run on
Linux; a check in Lightroom is Phil's (one file, once). rawler's writer
also writes a linear DNG from 16-bit RGB (`rgb_image_u16`), the kind
glitchRx wants.

**Same bytes everywhere.** Decoding is integer work. The demosaic
methods use only basic float operations (no `powf` or `exp`, no fused
multiply-add, a cube root built from basic operations), and threads
split the work into independent tiles. The same file gave the same bytes
on 16 threads and on 1. The only platform-dependent call on the path is
`powf` in rawler's sRGB curve, which the crate replaces with its own
(glitchRx's `dsp::pow` rule). So glitchRx's option (a) looks cheap:
development made deterministic, with golden hashes on the raw fixtures.
Not yet proven on ARM; an ARM run belongs in the first slice if a machine
is at hand, or the hashes start per platform until one is.

**The embedded JPEGs.** A RAF's is 4416x2944 and carries the film
simulation. A CR2's is full size (5472x3648). Both stay the grid's and
the loupe's picture, as now.

## How it runs (technical; my call unless you object)

- **One new crate, `crates/rx-raw`** (name is yours; see question 6), no
  dependency on either app or on glitchrx-core, GPL-3.0-or-later, plain
  numbers and `Vec<u16>` at its edges (D-48). It holds the decoder (rawler
  underneath), the develop, and the DNG writer.
- **Develop in two halves.** The slow half (decode, demosaic, crop to the
  picture, turn upright) runs once per photo and its result, linear
  camera color in floating point, is kept. The fast half (white balance,
  exposure, highlights, the camera's color matrix to sRGB, the tone curve,
  the sRGB curve) runs on that every time, at the size being drawn. White
  balance is applied after demosaicing, as rawler does, so changing it
  never repeats the slow half.
- **Kept where.** The slow half for the photo being edited stays in memory
  (one or two photos, about 300 MB each at full size); a preview-sized copy
  goes in the cache folder so going back to a photo is quick. The cache
  stays disposable: everything in it can be made again from the raw.
- **One raw develop at a time,** queued, so two people (or two tabs) never
  hold four copies, and memory stays well under a `MemoryMax=3G`.
- **16 bits after developing.** The developed picture enters the steps as
  glitchRx 0.6.0's 16-bit raster. photoRx's own tools (rx-develop) learn to
  run at 16 bits too, following glitchRx's D-97 (glitches on the 8-bit
  view, photo tools at 16). Without that, a raw would be cut to 8 bits
  right after developing and the gradients would band (question 4).

## Questions for Phil

### 1. Where the raw settings live

A raw needs a few settings that only make sense before the picture is
finished: white balance from the sensor's own numbers, exposure without
clipping, and highlight recovery. photoRx already has Exposure and White
balance as steps, which work on any finished picture.

- **A. A `[develop]` table, owned by a "Raw" card or screen,** as the crop
  screen owns `[frame]`:

  ```toml
  [develop]
  white_balance = "as-shot"   # or a temperature and tint
  exposure = 0.7              # stops
  highlights = 60             # recovery, 0 to 100
  ```

  Shown only on raws. The Exposure and White balance steps stay for
  everything else, and still work on a raw, after developing.
- **B. No raw settings in 0.7.0.** Develop as shot with a fixed
  highlight roll-off; all adjusting through steps. Least to build and
  what glitchRx starts with. Costs most of the reason to edit a raw: the
  steps see the picture already clipped at white.
- **C. The Exposure and White balance steps move inside development on a
  raw,** when they are first in the list. Nothing new on screen, but a
  step quietly means something different on a raw than on a JPEG, and
  moving it down the list changes what it does.

**Recommendation: A.** It is where the highlight detail comes from, it
gives glitchRx the "stated and recordable" settings it asked for, and it
follows the frame's rule: settings that belong to one stage live with
that stage, not in the step list. The settings' names, the card's look
and which three to start with are a later options round.

### 2. How a raw looks when it opens

Sensor data with only the color math applied looks flat and dull next to
the camera's JPEG. Every raw developer adds a default tone curve.

- **A. A plain, neutral curve of photoRx's own:** a gentle S with a soft
  shoulder that rolls highlights off instead of clipping them. Close to
  Lightroom's "Adobe Standard" or darktable's sigmoid in spirit. Same for
  every camera.
- **B. Try to match the camera's JPEG,** film simulation included. Not
  possible honestly: Fujifilm does not publish its simulations, and
  imitations are guesses.
- **C. Linear and flat,** leave the look to steps. Accurate but every raw
  needs work before it looks like a photo.

**Recommendation: A,** with a side-by-side in the first slice so you judge
it on your own photos before it is fixed. Expect the X100V's raws to look
less "Fuji" than their JPEGs; that is the trade of editing the raw.

### 3. Edits made on raws before 0.7.0

Prod has 0.6.0 since today, so you may already have edits on RAFs. They
ran on the embedded JPEG. Developing the raw instead changes how they
look (no film simulation, more highlight detail, a larger picture).

- **A. Old edits keep their JPEG,** recorded in the setlist
  (`source = "embedded"`), and a one-tap "develop the raw instead" on the
  photo switches it. New edits develop the raw.
- **B. Every raw edit switches to the raw at once.** Simpler, but an edit
  you were happy with changes look without asking.

**Recommendation: A.** It is the versioned-formats rule (old data opens and
looks the same); the switch costs one small control. The wording is yours.

### 4. 16 bits in photoRx's own steps, now

- **A. Yes, in 0.7.0.** rx-develop's tools run at 16 bits (they already
  compute in floating point; their edges change), and photoRx follows
  glitchRx's D-97 for glitch steps. A raw's setlist records `depth = 16`,
  as glitchRx's do. This also fixes a gap the pin move opened: a 16-bit
  glitchRx project opened in photoRx today renders at 8 bits.
- **B. Later.** Raws developed, then cut to 8 bits for the steps.

**Recommendation: A.** glitchRx 0.6.0 did the hard part; without it the
raw's gradients band after the first strong step, which is what editing
the raw was meant to fix.

### 5. What a DNG export holds

- **A. An unedited RAF or CR2 becomes a raw DNG** (mosaic kept, lossless,
  as above; the original not embedded). **An edited photo, raw or not,
  becomes a linear DNG** with the edit applied, at 16 bits, which is
  glitchRx's kind. So "DNG" in the export list always means "the picture
  as you see it, as a DNG another editor can develop further".
- **B. Raw DNG only,** offered only for raw files, edits ignored (as
  dnglab does). Simpler, but "export" quietly drops the edit.
- **C. Both kinds offered by name** in the export dialog.

**Recommendation: A.** One meaning for "DNG", and no export silently loses
an edit. Location: a raw DNG copies the camera's metadata, GPS included;
I would remove the location, as projects do (D-57), unless you want it
kept. Embedding the original: off, an option later if wanted.

### 6. The crate's name

`rx-raw` (beside `rx-develop`), or a fold into `rx-develop` (one shared
crate for all of photoRx's picture work, so glitchRx pins one thing). My
lean: **`rx-raw`, separate,** because it pulls in rawler and its
dependencies, which glitchRx's users of `rx-develop` alone should not
need. Your call.

## What glitchRx gets (its nine points)

1. **A developed picture at 16 bits:** `develop(bytes, &Develop) ->
   Picture { width, height, samples: Vec<u16> }`, R, G, B interleaved,
   rows top to bottom, no padding, upright: glitchRx's `Raster16` layout,
   wrapped with no copy. sRGB primaries and the sRGB curve, as glitchRx
   recommended; no ICC needed.
2. **Settings stated and recordable:** the `[develop]` table (question 1),
   its defaults "as shot", with the crate's own types for reading and
   writing it, as `[frame]`. glitchRx copies it or starts with defaults
   only, as its brief says.
3. **Reproducibility:** option (a), deterministic development with golden
   hashes on the fixtures, as far as measured (see "Same bytes
   everywhere"). rawler's version pinned exactly (`=0.8.0`) and recorded.
4. **Header and preview without a full decode:** `probe(bytes)` for size,
   camera and orientation (about 40 ms), `preview(bytes)` for the embedded
   JPEG (about 50 ms).
5. **Speed and memory:** the tables above; the server's figures come in
   the first slice (prod's cores are fewer).
6. **Fixtures:** CC0 files from raw.pixls.us (an X-Trans RAF, a CR2, a
   DNG) are 20 to 50 MB each, too big for git. Proposed: `just fixtures`
   downloads them once into a gitignored folder, by fixed URL and
   checksum; tests that need them say "skipped" without them; plus a tiny
   DNG made by the crate's own writer, committed. To confirm in slice 1
   that raw.pixls.us has the X100V and 6D under CC0.
7. **One DNG writer:** `write_raw_dng` (photoRx's RAF or CR2 conversion)
   and `write_linear_dng(width, height, &[u16], metadata)` (glitchRx's),
   both on rawler's writer. Checked by reopening in darktable here, and
   in Lightroom by Phil.
8. **Licenses:** rawler LGPL-2.1; its dependencies listed in the first
   slice and added to both apps' credits.
9. **A pin like the others:** glitchRx pins photoRx's tag; breaking
   changes listed in photoRx's CHANGELOG under "For code using rx-raw".

## Slices

1. **The crate, alone.** Decode, the slow and fast halves of developing,
   the default tone curve, golden hashes, fixtures, licenses, timings on
   prod. A side-by-side of default looks for question 2 (your photos, in
   the scratchpad only).
2. **Raws open in edit mode** at 16 bits; rx-develop at 16 bits; `depth`
   in the setlist; old raw edits keep their JPEG (question 3).
3. **The raw settings** (question 1), after an options round on the card.
4. **DNG export,** both kinds (question 5), checked in darktable and by you
   in Lightroom.
5. **Docs and handoff:** SPEC, CHANGELOG ("For code using rx-raw"),
   VOCAB, and the note to glitchRx.

## Risks

- **Server speed.** A full X-Trans develop could take 5 to 10 seconds on a
  small CPU. The kept slow half means it is paid once per photo; the first
  open shows the embedded JPEG until the raw is ready.
- **Markesteijn in rawler is new** (2026, rewritten from an incomplete
  original). It looked right on one photo; the first slice checks more,
  including high ISO and strong highlights, against darktable.
- **The look.** Fujifilm shooters often love the JPEG colors. The raw will
  look different, and question 2 is where that is decided.

## As built: the note to glitchRx (2026-12-04)

photoRx 0.7.0 ships rx-raw. glitchRx pins it as it pins nothing else yet:

```toml
rx-raw = { git = "https://github.com/philcifone/photorx.git", tag = "v0.7.0" }
```

Read `crates/rx-raw/README.md` first, then CHANGELOG "For code using
rx-raw". Against glitchRx's nine points, what changed from the plan above:

- **1, 2.** As planned. `Develop` holds `temperature`, `tint`,
  `exposure`, `highlights` and `shadows` (shadows came in slice 3), plus
  `version`. `Sensor::as_shot_white` gives the sliders' starting point and
  `Sensor::neutral_at` the gray-point picker's answer.
- **3.** Golden hashes hold on x86-64, debug and release, 1 and 3
  threads. ARM is not checked.
- **6.** `just fixtures` downloads three public-domain raws (an X100V RAF,
  a 6D CR2, a Pixel 3a DNG); their tests say "skipped" without them. The crate's
  own small DNGs are made in the tests, not committed.
- **7.** The writers' names and shapes differ from the plan:
  `dng::from_raw(bytes, file_name, software)` and
  `dng::linear(&Picture, Option<&[u8]>, software)`, where the second
  argument is the raw the picture came from (its camera, lens, date and
  location are copied). A linear DNG holds sRGB, so convert a picture in
  another color space first (photoRx uses moxcms). Checked in darktable,
  both kinds; with darktable's default curve off, a linear DNG renders
  within a quarter of a level of the picture written. Not checked in
  Lightroom.
- **New:** rawler 0.8.0 reads a DNG made from an X-Trans RAF with its
  color pattern shifted the wrong way (any converter's DNG, ours
  included). rx-raw corrects it, and a test fails when a later rawler
  fixes it itself.
- **New:** rx-raw recognizes the linear DNGs it wrote (by their camera
  name, `dng::LINEAR_CAMERA`) and develops them with no look, so a
  glitchRx export reopened in either app comes back as it went in.

- **New:** iPhone ProRAW (checked on two iPhone 17 Pro Max files):
  "JPEG Lossless" opens; its white balance is in `AnalogBalance`, which
  rx-raw now applies. "JPEG-XL Lossless" (10 bits) makes rawler panic, so
  rx-raw refuses it with an error first, and turns any rawler panic into
  an error. Worth an issue upstream (dnglab) when Phil chooses.

What stays photoRx's own: the Raw card and screen (D-62), the look's
name, and the rule for which kind of DNG an export writes (D-63).
glitchRx decides its own card, wording and export rule (its brief, and
an options round with Phil).
