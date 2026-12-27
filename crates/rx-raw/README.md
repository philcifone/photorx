# rx-raw

Raw photos for photoRx and glitchRx: Fujifilm RAF (X-Trans included),
Canon CR2 and DNG, decoded and developed into 16-bit sRGB pictures. It is
shared under photoRx's SPEC D-48 and D-60 and lives in photoRx's
workspace. GPL-3.0-or-later. It does not depend on either app or on
glitchrx-core.

## Using it

From glitchRx (or any other crate), pinned to a photoRx tag:

```toml
rx-raw = { git = "https://github.com/philcifone/photorx.git", tag = "vX.Y.Z" }
```

```rust
// Size, camera and orientation, without decoding (tens of milliseconds).
let info = rx_raw::probe(&bytes)?;
// The JPEG the camera stored inside, decoded and upright, if any.
let preview = rx_raw::preview(&bytes)?;
// Decode once (the slow half), then develop as often as settings change.
let sensor = rx_raw::Sensor::decode(&bytes)?;
// At least 2048 pixels on the long side, by a whole factor (2080 for a
// 6240-pixel RAF).
let picture = sensor.render(&rx_raw::Develop::default(), Some(2048))?;
// Or both at once, full size.
let picture = rx_raw::develop(&bytes, &rx_raw::Develop::default())?;
```

A `Picture` is `width`, `height` and `samples: Vec<u16>`: R, G, B
interleaved, rows top to bottom, no padding, upright, sRGB. That is
glitchRx's `Raster16` layout, so `Raster::from_samples(w, h, samples)`
takes it without copying.

`Develop` is the `[develop]` table of a setlist (serde, unknown fields
refused, zeros left out): white balance as `temperature` (kelvin) and
`tint` (green -100 to magenta 100), each left out for the camera's own,
then `exposure`, `highlights` and `shadows`. Its `version` says which developing made
the picture, its look included: 1 and 2 share the first look (`LOOK_1`), 3 has
a softer, deeper black and more contrast (`LOOK_3`), and 4 is 3 with color noise
cleaned at 25 unless `color_noise` says otherwise (a 0 is written). Every version keeps
rendering as it did, so an app must keep the version with each edit; a newer
one is refused with a message.

```rust
// Where the white balance sliders start: the camera's own.
let (kelvin, tint) = sensor.as_shot_white().unwrap_or((5500.0, 0.0));
// The gray-point picker: the white balance that makes a spot neutral
// (x and y as shares of the upright picture).
let picked = sensor.neutral_at(0.4, 0.6);
```

Writing DNG:

```rust
// A raw rewritten as a raw DNG: the sensor's data, lossless, with the
// camera's metadata; the original not embedded.
let dng = rx_raw::dng::from_raw(&bytes, "DSCF0042.RAF", "glitchRx 0.7.0")?;
// A finished 16-bit sRGB picture as a linear DNG, with the camera's
// metadata from the raw it came from, if any.
let dng = rx_raw::dng::linear(&picture, Some(&bytes), "glitchRx 0.7.0")?;
```

A linear DNG holds linear sRGB (the picture's sRGB curve undone), says
so with its color matrix, and asks readers for no tone curve of their
own (`ProfileToneCurve`). Convert a picture in another color space to
sRGB first. rx-raw develops its own linear DNGs with no look, so they
come back as they went in.

`wb` holds the conversions between temperature and tint and the camera's
channel multipliers, through the camera's color matrix (as the DNG
specification derives white balance).

## The same bytes everywhere

A raw and its settings give the same picture on every machine. Golden
hashes in `tests/fixtures.rs` hold the promise:

- decoding is integer work;
- demosaicing and developing use only `+ - * /`, with no fused
  multiply-add and this crate's own `pow`;
- threads split the work into independent pieces;
- rawler is pinned to an exact version.

So far this is checked on one x86-64 machine, in debug and release builds,
on 1 and 3 threads. It is not yet checked on ARM.

## Fixtures and timing

`just fixtures` downloads three public-domain raws (see
`fixtures/README.md`). Without them, their tests say "skipped".

To measure a machine:

```text
cargo run --release -p rx-raw --example timing -- PHOTO.RAF
```

## Licenses

- rx-raw: GPL-3.0-or-later.
- rawler 0.8.0 (the decoder behind dnglab): LGPL-2.1, which GPL-3.0
  allows (LGPL-2.1 section 3).
- Every other dependency (about 100 crates, through rawler) is under
  Apache-2.0, MIT, BSD-3-Clause, Zlib or Unicode-3.0.

To list them:

```text
cargo tree -p rx-raw -e normal --prefix none -f "{p} {l}" | sort -u
```
