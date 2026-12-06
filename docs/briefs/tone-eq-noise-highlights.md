# Brief: a tone equalizer, raw noise reduction, rebuilt highlights

Phil, 2026-12-05, added to 0.10.0 (D-67's release): "Option A" (a tone
equalizer as a step), and "I want the raw tools built in this release.
Especially noise reduction and highlight reconstruction. Lens
corrections can wait."

Three features, each its own options round below. Order of building:
rebuilt highlights first (smallest, and the clipping view helps judge
everything after it), then noise reduction, then the tone equalizer.

## 1. Tone equalizer (name to be chosen)

```
Feature:    a step that brightens or darkens the photo by brightness range
Size:       feature (about two days)
Problem:    Highlights and Shadows (raw) and Curves move every pixel by
            its own value, so a strong move flattens texture or folds the
            curve. There is no way to say "this range of brightness, one
            stop up" and keep the detail inside it.
Moment:     after the raw settings, balancing a scene: a face in shade,
            a bright sky, on the desktop or the phone.
Done:       a curve across brightness (black to white, in stops) where
            up is brighter and down is darker, drawn over the photo's own
            brightness; regions move, their texture stays.
Must keep:  the Raw sliders as they are (local Highlights and Shadows is
            on hold, Phil 2026-12-05); every other step unchanged.
Out of:     contrast by size (darktable's contrast equalizer; later, if
            missed); masks beyond what every step already takes.
Feel:       darktable's tone equalizer; the Neutrals tab's editor.
Reversible: a new step id (`toneeq`, internal; the shown name can change
            freely). Its settings are a curve's text and plain numbers.
```

**How it works.** The photo's brightness is measured on an edge-aware
blur (Local contrast's guided filter, on a reduced copy), so each region
gets one brightness and edges stay sharp. The curve turns that
brightness into a gain in stops (up to 2 either way), applied in linear
light. The texture inside a region rides along unchanged. Across: 8
stops below white to white. Works on any photo, raw or not.

```
 A. A curve                        B. A slider per stop             C. A curve, and the map (recommended)
 ┌─ Tone equalizer ────────────┐   ┌─ Tone equalizer ───────────┐   ┌─ Tone equalizer ────────────┐
 │ +2 ┊         ╭─╮            │   │ -8  ───●──────   +0.0      │   │ +2 ┊         ╭─╮            │
 │  0 ┊────────╯   ╰─────────  │   │ -7  ─────●────   +0.4      │   │  0 ┊────────╯   ╰─────────  │
 │ -2 ┊  ▂▃▅▆▇▆▅▃▂ (photo)     │   │ ... nine in all            │   │ -2 ┊  ▂▃▅▆▇▆▅▃▂ (photo)     │
 │    black ──────────── white │   │  0  ──●───────   -0.5      │   │    black ──────────── white │
 │ Size  ─────●─────           │   │ Size  ─────●─────          │   │ Size  ─────●─────           │
 │ [text]                [pip] │   └────────────────────────────┘   │ [text]   [show map]   [pip] │
 └─────────────────────────────┘                                    └─────────────────────────────┘
```

- **A.** The Neutrals tab's editor, reused: brightness across, a gray
  ramp under it, the photo's brightness behind the curve. The pipette
  (Hue curves' loupe) puts a point at the brightness of a spot on the
  photo, ready to drag. One slider, Size: how large a region moves as
  one.
- **B.** darktable's "simple" tab: nine sliders, one per stop. Exact,
  but a tall card, and long on a phone.
- **C.** A, plus a key that shows the brightness map on the stage
  (gray, as the masks' overlay is shown), so Size is not guesswork:
  too small and texture flattens, too large and edges glow. Costs one
  key.

**States.** A flat curve changes nothing (the card dims as any step's
does); the map shows only while its key is on and the card is open; the
pipette's note when a spot is outside the range (pure black).

## 2. Raw noise reduction

```
Feature:    Noise and Color noise in the Raw sensor settings
Size:       feature (about two days)
Problem:    high-ISO raws show grain and colored blotches; the steps see
            them only after the tone curve, too late to separate cleanly.
Moment:     night and indoor shots, zoomed in to check.
Done:       two sliders (luminance, color) that clean the raw before its
            tone; zoomed patches and the export show the same.
Must keep:  a raw with neither set renders as today.
Out of:     per-camera noise profiles; lens corrections (later: they
            need lens data, see the reply of 2026-12-05).
Feel:       Lightroom's Noise Reduction (Luminance, Color).
Reversible: two new keys in the `[develop]` table, part of developing
            version 2 (not yet released), so no version of their own.
```

**How it works.** On the kept sensor data (linear, demosaiced), after
a square root that evens out how noise grows with brightness: a wavelet
(a trous) split into fine to coarse detail, each level shrunk toward
zero by a threshold set from the photo's own noise (measured on its
finest level, so no camera profiles). Color is treated separately from
brightness and at coarser levels, since color noise comes in blotches.
At the preview's size the noise is measured again, so the preview is
honest: little noise shows until you zoom.

## 3. Rebuilt highlights

```
Feature:    rebuild a clipped channel from the ones that did not clip
Size:       feature (about a day)
Problem:    where one channel clipped (a red sky at sunset, a bright
            flower), photoRx eases all three to the level they share:
            white-ish, and the color and detail in the other two are
            thrown away.
Done:       a switch that rebuilds the clipped channel from the color
            around the clipped area, so the sky stays orange and minus
            Highlights brings back detail the unclipped channels held.
            Where all three clipped, nothing to rebuild: white, as now.
Must keep:  never pink; all-clipped areas white.
Reversible: one key in the `[develop]` table (version 2).
```

**How it works.** For each clipped pixel, the clipped channel is
estimated from the unclipped ones using the color measured along the
edge of the clipped area (on a reduced map, for speed). The result may
be brighter than the old white; the roll-off and minus Highlights bring
it down.

**Show clipped.** A key that marks the raw's clipped areas on the photo
with diagonal stripes (video's "zebras"), so they cannot be mistaken for
a red in the photo or the masks' red overlay. The one item from the
"gaps" list worth pulling forward: rebuilding is hard to judge without
seeing what clipped.

## The Raw bar: where 2 and 3 go

```
 A. All in the bar                 B. A Detail key (recommended)          C. Tabs
 ┌─ Raw sensor ─────── pip  crv┐   ┌─ Raw sensor ──── pip  crv  det┐     ┌─ Raw sensor ─────────────┐
 │ Temp  Tint  Exp  High Shadow│   │ Temp  Tint  Exp  High Shadow  │     │ [ Tone | Color | Detail ]│
 │ Whites  Blacks              │   │ Whites  Blacks                │     │  one tab's controls      │
 │ Noise  Color noise          │   │ ─ Detail (opens on demand) ── │     └──────────────────────────┘
 │ Rebuild highlights    (o )  │   │ Noise         ────●─────      │
 └─────────────────────────────┘   │ Color noise   ──●───────      │
                                   │ Rebuild highlights     (o )   │
                                   │ Show clipped           (o )   │
                                   └───────────────────────────────┘
```

- **A.** Everything always shown. Simplest; the bar grows by two rows
  and a switch on every raw, used or not.
- **B.** A third key beside the pipette and Curve, opening a Detail
  section as the Curve key opens the curve. The tone dials stay
  together; lens corrections have a home when they come. New controls
  are plain sliders and iOS switches (no tick dials).
- **C.** Tabs: tidy, but a rework of a bar that works, and one more tap
  for everything.

**Defaults.** Noise, Color noise and rebuilding off unless set: a raw
already seen keeps its look (recommended). The other way, on by default
(Lightroom's Color 25), every raw without an edit changes once, its
thumbnails included.

**Also raised (no-tick-dials memory):** the Raw dials are on hold for a
restyle; this touches the Raw bar, so it is the moment to restyle them
to match the new sliders, or to keep holding.
