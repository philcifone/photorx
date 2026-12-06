# Brief: tone and color tools (0.10.0)

**Decided** (Phil, 2026-12-05, on the questions below; SPEC D-67):
1. Clarity is named **Local contrast**.
2. The color tool is **Hue curves** ("as long as that's what it does"). Renamed
   **Hue EQ** before release, its Neutrals tab made a step of its own,
   **Neutrals EQ**, and Blacks and Whites labeled Black point and White
   point (Phil, 2026-12-05; SPEC D-67).
3. Raw sensor: **option B**, Blacks and Whites plus a tone curve.
4. Hue curves gets **a Neutrals tab** as well, so it is all in one
   ("I'd like that tool to kind of be all in one"); **Color balance
   stays** ("some people like that").
5. It is **0.10.0**; finding things moves to 0.11.0, export and print to
   0.12.0.

Layout: one step with tabs (option A), implied by the Neutrals tab.
Correction to the first draft: glitchRx's engine already runs at 16 bits
(its v0.7.0, pinned by photoRx, runs Curves at 16 bits on raws), so the
Curves step is not 8-bit; see "A tone curve in the Raw sensor" below.

Phil, 2026-12-05: a clarity step ("the magic sauce ... can I tune its look
myself, or make it legit?"), Photoshop's Selective Color and darktable's
color equalizer as one legit tool of photoRx's own, and Blacks and Whites
for the Raw sensor ("does a tone curve feature for the raw sensor make
sense? ... I'm personally just very fond of a tone curve").

Already decided by Phil (2026-12-05):

- Clarity is **a step**, not a raw setting, with Amount, Size and a
  midtones control, done properly (edge-aware, no halos).
- Selective Color and the color equalizer become **one tool** with the
  agent's ideas: the photo's own colors behind the curve, tapping a color
  on the photo, a perceptual color space, grays never moving.
- **Blacks and Whites** join the Raw sensor.
- **No tick-mark dials on new steps**: they use the step cards' plain
  sliders. The Raw screen's ruler dials are on hold, to be looked at later
  ("look too much like iPhone ... differ too much from the other sliders").
- All of it goes in the **shared crates** (D-48): `rx-develop` for steps,
  `rx-raw` for raw settings, so glitchRx can take any of them up later, in
  its own release, or not.

Three features, each sized **feature** (brief, options round, build).
Together they are one release's worth of editing; which release is
Phil's call (see Questions).

## The brief

**Problem.**
- Midtone contrast ("clarity") is the thing Phil reaches for most, and
  photoRx has none. The usual slider is a large, soft unsharp mask, which
  leaves halos at edges and the crunchy "HDR" look.
- Changing one family of colors (greens less yellow, skin warmer, a blue
  sky deeper) takes HSL's six fixed ranges today. Nothing works on a
  color's exact hue, and nothing shows where the photo's colors are.
- The Raw sensor's tone is set by Exposure, Highlights and Shadows; the
  ends (how deep black goes, where white sits) have no control, and Phil
  would rather shape tone with a curve.

**Moment of use.** In edit mode, after the raw is set: on the desktop
with a mouse for careful work, on the phone for a quick look. Clarity and
the color tool are steps, so masks apply ("clarity on the sky only").

**Done looks like.** A photo can get halo-free local contrast at any
size from fine texture to big shapes; any color in it can be shifted,
saturated or brightened by picking it on the photo; and a raw's black and
white points (and, if Phil chooses, a tone curve) are set in the Raw
sensor, at full precision, before anything is cut to 8 bits.

**Must keep.** Steps look and work like the others (step cards, plain
sliders, masks, opacity). Untouched settings change nothing: a step at
its defaults, or a raw with Blacks and Whites at zero, renders exactly as
before. Old setlists open the same.

**Out of scope.** Photoshop's CMYK ink model (see below); a waveform or
vectorscope; auto tone; presets.

**Feel.** Plain and exact, as Levels and Curves are. darktable's
equalizer and Resolve's hue curves are the kind of tool, not the look:
no copied layout, wording or icons.

**Reversible?** The tool ids written in setlists (`clarity`, `huecurves`
or whatever the names become) and the raw settings' names (`blacks`,
`whites`) are permanent once released; everything on screen can change.
Hence the naming questions below come first.

## How each one works (in plain words)

### Clarity: local contrast without halos

The picture is split in two with an **edge-aware blur**, one that smooths
within areas but stops at edges: a smooth **base** (the broad light) and
a **detail** layer (the picture minus the base). Clarity turns the detail
up and puts the two back together. A plain blur bleeds across a bright
edge, so the detail layer there holds a glow that turns into a halo when
boosted; an edge-aware one does not, which is what makes this the "legit"
version your college friends were pointing at.

photoRx already has the right blur: the **guided filter** inside Sharpen
and noise (`rx-develop/detail.rs`). It runs in time proportional to the
pixels whatever the size, so a large Size costs no more than a small one.

Settings (plain sliders):
- **Amount**: -100 to 100. Negative softens (a gentle "glow" look) as
  positive sharpens structure.
- **Size**: the blur's radius, as a share of the picture's long side, so
  a preview and the export look alike: small is texture (skin, fabric),
  large is structure (clouds, buildings). Lightroom's separate Texture
  and Clarity are this one slider at two settings.
- **Midtones only** (working name): 0 to 100, how much the darkest and
  brightest tones are spared; at 100 the effect fades to nothing toward
  black and white, as most clarity sliders do quietly. This is what keeps
  skies from going gray and shadows from going muddy.

It works on brightness only (so colors do not shift), in linear light,
at the photo's depth (16 bits on raws).

A heavier alternative, the **local Laplacian filter** (darktable's local
contrast), is a little cleaner still but several times slower. The
guided filter first; the other only if the result asks for it.

### The color tool: curves across the hue circle

Across the bottom: every hue, red through yellow, green, cyan, blue,
magenta and back to red (the two ends are the same color). The curve says
how much each hue changes. Three curves, one per tab:
- **Hue**: shift the color (greens toward yellow or toward cyan).
- **Saturation**: more or less colorful.
- **Brightness**: lighter or darker, keeping the hue.

What makes it photoRx's own, and legit:
- **The photo's own colors behind the curve**: a strip showing how much
  of each hue the photo holds, so you can see where its greens actually
  sit before touching anything.
- **Pick on the photo**: tap a color in the photo (the Raw screen's
  magnifying loupe, reused) and a point lands on that hue in the open
  tab; drag up or down to change it. Points can also be added on the
  curve, as in Curves.
- **OKLCh**, a perceptual color space: changing brightness does not shift
  the hue, and equal steps look equal. HSL (glitchRx's `hsl`) is the
  classic one and fine for glitch work, but its "lightness" changes
  blues and yellows very differently.
- **Grays never move**: each pixel's change is scaled by how colorful it
  is, so neutrals, whites and blacks stay put (as glitchRx's HSL does).
- **Smooth and periodic**: a smooth curve through the points that wraps
  around, so red at the right end meets red at the left without a seam.

**What becomes of Selective Color.** Photoshop's dialog adds or removes
cyan, magenta, yellow and black ink in one color family, a model from
print work: cyan is the opposite of red, so "less cyan in Reds" makes
reds redder. Its families are this tool's hues. Its other useful half,
**Neutrals, Whites and Blacks** (tinting grays by tone, the color balance
use your friend meant), is what photoRx's existing **Color balance**
(shadows, midtones, highlights) does. So the CMYK dialog itself is not
copied; see question 4.

### Raw sensor: Blacks, Whites and maybe a tone curve

The Raw sensor's tone today is one curve made of steps (`rx-raw`
`curve.rs`): the highlight roll-off, the sRGB curve, the default look's
gentle S, then Highlights and Shadows. Blacks and Whites join it:
- **Whites**: -100 to 100. Moves where the brightest tones land: up
  brightens the top end until the sensor's whitest detail just reaches
  white; down holds it back below white. Works before anything is
  clipped, so it can bring back what a later Levels step cannot.
- **Blacks**: -100 to 100. How deep the darkest tones go: down makes a
  true black sooner (more punch), up lifts black to a faded gray (the
  film look).

**A tone curve in the Raw sensor: does it make sense?** Not pointless, so
long as it is clear what it adds. A Curves step exists already (glitchRx's
`curves`), and it already runs at 16 bits on raws (glitchRx's engine was
widened; an earlier draft said 8, wrongly). So the Raw curve's gain is not
precision so much as place: it sits with the raw's other tone controls,
shapes the tone in floating point right after the sliders, and is part
of how the raw is developed rather than a step on top. It reuses the
Curves step's editor (`CurveField`), so it looks and works the same. The
sliders stay for quick moves; the curve is for shaping. That is option B
below, which Phil chose.

### The Neutrals tab (proposal, Phil's call before slice 4)

The other three tabs run across the hue circle and leave grays alone;
Neutrals is the opposite, working only on grays and near-grays (the more
colorful a pixel, the less it changes). Across the bottom runs brightness,
black to white; two curves tint the grays at each brightness:

- **Temperature**: cooler (blue) below the middle line, warmer (amber)
  above it.
- **Tint**: greener below, more magenta above.

These are White balance's own two axes, so the words already mean
something in photoRx. Cool shadows and warm highlights, a cast taken out
of just the whites, a faded green in the blacks: Selective Color's
Whites, Neutrals and Blacks rows, but smooth across every brightness
rather than three fixed bands. Color balance stays as it is, for the
three-band way of working.

## Questions for Phil (answered above)

1. **Clarity's name.** The setlist id follows it and never changes.
   - **Local contrast** (recommended): says what it is, fits the plain
     names photoRx uses (Exposure, White balance, Sharpen and noise), and
     covers texture to structure, which the Size slider spans.
   - **Clarity**: friendly and well known; Lightroom, Capture One and
     Affinity all use it, so it is generic, not a brand.
   - **Definition** or **Structure**: other apps' words for the same.
   And the third slider: "Midtones only", "Protect tones", or another?
2. **The color tool's name.**
   - **Hue curves** (recommended): plain, and the common term for this
     kind of tool (Resolve's Hue vs Hue, Hue vs Sat, Hue vs Lum).
   - **Color curves**: friendlier, but easy to confuse with Curves'
     red, green and blue channels.
   - **Color equalizer**: darktable's name; better avoided as ours.
   - **Selective color**: Photoshop's name for a different (CMYK) tool.
3. **Raw sensor, option A, B or C** (sketches below).
4. **Neutrals**: leave tinting grays to Color balance (recommended), or
   give the color tool a fourth tab that works by brightness?
5. **Which release.** These could be 0.10.0 ahead of "finding things", or
   follow it. The agent's suggestion: right after keywords (0.9.0), as
   0.10.0 "tone and color", moving finding things to 0.11.0.

## Options round

### Clarity: a step card with three sliders (no options needed)

It is built from what exists: a step like Sharpen and noise, three plain
sliders, the Blend section with opacity and masks. One layout question
only: none, unless Phil wants one.

### The color tool: where the three curves live

```
 A. One step, three tabs (recommended)   B. Three steps          C. One curve, a menu
 ┌───────────────────────────────┐     ┌──────────────────┐     ┌──────────────────┐
 │ Hue curves              ◉ ⋯   │     │ Hue curve     ◉  │     │ Hue curves    ◉  │
 │ [ Hue | Saturation | Bright ] │     │ ╭─────────────╮  │     │ Change: [Hue ▾]  │
 │ ╭───────────────────────────╮ │     │ │  curve      │  │     │ ╭─────────────╮  │
 │ │ ▁▂▅▇▅▂▁  ▁▁  ▂▃▂  (colors)│ │     │ ╰─────────────╯  │     │ │  curve      │  │
 │ │ ────●────●──╮  ●──────── │ │     ├──────────────────┤     │ ╰─────────────╯  │
 │ │            ╰●           │ │     │ Saturation curve │     └──────────────────┘
 │ ╰───────────────────────────╯ │     │ ...              │
 │ red  yellow green cyan blue  │     ├──────────────────┤
 │ ⌖ Pick on the photo           │     │ Brightness curve │
 └───────────────────────────────┘     └──────────────────┘
```

- **A.** One step holds all three; tabs as the segmented control photoRx
  already uses. A dot on a tab when that curve is not flat. One mask for
  all three. Cost: the card is tall; the tabs hide two curves at a time.
- **B.** Three separate tools. Each is simple and can have its own mask.
  Cost: three entries in the tool rail, and a typical edit adds two or
  three steps for one idea.
- **C.** One curve and a drop-down. Cost: a drop-down hides what else is
  set, and photoRx avoids drop-downs (Phil chose "date only, no
  drop-down" for the sort).

Under the photo strip, the hue ramp says which color is where. On a
phone the curve takes the card's full width; points keep the Curves
editor's touch rules (drag a point, double-tap to remove, a swipe
elsewhere scrolls).

### Raw sensor: Blacks and Whites, and a curve?

```
 A. Two more dials                  B. Dials, and a curve (recommended)   C. A curve instead
 ┌─ Raw sensor ──────────────────┐  ┌─ Raw sensor ──────────────────┐  ┌─ Raw sensor ──────────┐
 │ Temp  Tint  Exp  High  Shadow │  │ Temp  Tint  Exp  High  Shadow │  │ Temp  Tint  Exp       │
 │ Whites  Blacks                │  │ Whites  Blacks     [ Curve ]  │  │ ╭─────────────────╮   │
 └───────────────────────────────┘  │ ╭───────────────────────────╮ │  │ │  curve          │   │
                                    │ │  curve (opens on demand)  │ │  │ ╰─────────────────╯   │
                                    │ ╰───────────────────────────╯ │  └───────────────────────┘
                                    └───────────────────────────────┘
```

- **A.** Small (about half a day). The tone controls most photos need.
- **B.** A plus a Curve key that opens the Curves editor in the bar.
  About two days more. The curve is applied last in the raw's tone, at
  full precision.
- **C.** Highlights, Shadows, Blacks and Whites replaced by one curve.
  Fewest controls, but the quick moves become fiddly, especially on a
  phone, and edits already saved with Highlights and Shadows would need
  translating.

**The dials' style.** The Raw sensor's five dials have tick marks, which
Phil has put on hold. Blacks and Whites can match them now (one bar, one
style) and all seven change together when the bar is revisited, or be
plain sliders now, mixing two styles in one bar. Recommended: match now,
restyle together later.

## The states (feature-design 5)

- **Untouched:** a step at its defaults, or Blacks and Whites at zero,
  renders exactly as before (tested, byte for byte).
- **Masks and opacity:** clarity and the color tool take both, as every
  step does.
- **Phone and desktop:** the color tool's curve fills the card's width;
  the picker is the Raw screen's loupe, which works with a finger.
  Keyboard: the picker takes Enter and the arrows, as the gray-point
  picker does.
- **Preview and export:** clarity's Size is relative to the picture, so
  the reduced preview and the full export look the same (as Sharpen and
  noise's radius is).
- **A photo with few colors** (black and white, a gray scene): the
  color strip is flat; the curve still works on whatever color there is.
- **Light and dark themes:** the hue ramp and the color strip are colors
  in their own right and read the same on both.
- **Speed:** the guided filter costs the same at any Size; the color
  tool is per pixel with a table, like Curves.

## Under the hood (for the record)

- **Clarity** in `rx-develop` (`detail.rs` beside sharpening, or a module
  of its own): luminance in linear light, base from the guided filter,
  `out = base + detail * (1 + amount * weight(base))`, the weight falling
  toward black and white by the third setting. 16 bits on raws.
- **The color tool** in `rx-develop`, group `color`: OKLab per pixel,
  three smooth periodic splines (hue shift in degrees, saturation
  and brightness as factors), each sampled into a 360-entry table; the
  change scaled by chroma so grays stay. `ParamInfo` holds numbers only
  today; the curves need a text parameter (points, as glitchRx's `curves`
  writes them), so `rx-develop` gains a points kind, used here first.
- **The photo's color strip**: a small server call that counts hues in
  the preview (weighted by chroma), so the page does not read pixels.
- **Blacks, Whites (and the curve)** in `rx-raw`'s `[develop]` table:
  new fields, absent when zero, so older edits are unchanged and need no
  migration; the develop table's version stays.
- **glitchRx** can list any of these in its own release (D-48): they are
  in the shared crates, and nothing in them depends on photoRx.

## Slices

1. **Raw: Blacks and Whites** (option A's part of every option).
2. **Clarity**, the step, once named.
3. **The color tool's engine and card**: OKLCh, three curves, tabs (if
   A), adding points on the curve.
4. **Picking on the photo and the color strip.**
5. **The Raw tone curve**, if option B.

Each slice works on its own and is shown before the next.
