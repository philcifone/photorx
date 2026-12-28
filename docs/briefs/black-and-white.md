# Brief: black and white (0.19.0, phase 3)

Size: big feature. Options: round two is
`docs/options/black-and-white-2/index.html` (serve `docs/options`, open
`/black-and-white-2/`), seven questions, picked below; round one is
`docs/options/black-and-white/`. What is planned: ROADMAP, "Black and white". This holds
the problem, the limits, and what the engine needs.

**Problem.** A black and white photo has only its tones, and photoRx has no
tool that speaks of them that way. A color photo goes gray by draining HSL's
saturation, and how bright each color comes out is guesswork in the same card. A scan of black and
white film meets a list half full of tools that cannot help it, and split
toning means drawing two curves in Neutrals EQ.

**Moment of use.** Mostly on the phone. A scanned frame that is flat, or whose
shadows are blocked, wants contrast and one part of its range lifted, then
perhaps a tone. Or a color photo whose sky and wall should not be the same gray.

**Done looks like.** Paper grade, zones and a toner turn a flat scan into a
print in a minute, without a curve. One tap of a red filter darkens a sky.

**Must keep.**

- Works on film scans first: `.snrx` positives, older scans, gray stored as RGB.
- Each part is an ordinary step: masks, opacity, order, copies, on and off.
- An untouched step changes nothing.
- Steps already in an edit always show and run, whatever the list hides.
- Nothing adds grain unasked.
- Zone EQ, Neutrals EQ and Curves stay, unchanged; old edits render the same.

**Out of scope.** Naming or copying real films' looks as presets. Local dodge
and burn (a masked step does it). Printing.

**Feel.** A darkroom's words, plain controls. Pick by eye where a small print
can show it.

## After the first page

- **No faders.** The zones use the curve the app already has (Zone EQ's look),
  with its eleven dots already placed: they go up and down only.
- **By hand is up front**, open from the start, in Gray Mix and in Toning.
- Something seemed missing, not said what. Round two's guess: exposure, blacks
  and whites on Print; a balance between the two toning colors; Zone EQ's map
  and pipette.

## The picks (round two)

1. **The zone curve:** dots stay put; they go up and down only.
2. **The colors:** the same curve, with seven dots.
3. **Filters and toners:** keys below, which only move the dots or sliders above
   them, so nothing is hidden behind a preset.
4. **What else is on Print:** less: the grade and the zones.
5. **Three steps,** not one.
6. **Color tools on a gray photo:** hidden.
7. **The names:** plain.

And Toning's starting look is the user's: pick it, save the present one as it, or
overwrite it. Where that is kept is drawn in
`docs/options/toning-start/index.html`, to be picked before it is built.

## The states

- A gray photo: no color-into-gray step on offer. If an edit has one, it shows
  and does no harm.
- A color photo turned gray by a step counts as gray after it.
- A scan with a slight cast counts as gray; a color photo with little color
  does not. "Show color tools" overrides both.
- A mask on the toning alone; a toner over a part of the picture.
- Phone: eleven dots in 330 points, 33 apart, each with a finger-sized handle; a
  swipe elsewhere in the box scrolls.

## The engine

- **Zones** are equal steps of CIE lightness: 0 black, V middle gray (18%),
  X paper white. Zone EQ's run over 8 stops of light, so the two scales
  differ. What is shared is the edge-aware map of areas
  (`rx-develop`, `local.rs`), so texture inside a zone stays.
- **Paper grade** is an S-curve about zone V. Grade 2 is the straight line,
  higher is steeper and lower flatter, in halves. Zones first, then grade.
- **Dots that stay put** are `CurveField` with its points locked across; the
  setting is the same curve text (`IN:OUT/...`), so the renderer reads any curve.
- **Color into gray** is one curve round OKLCh's hues, in stops, scaled by chroma,
  so grays never move. A filter or film (its shares of linear red, green and blue)
  only works out where the dots go. Infrared can only be imitated.
- **Toning** is a color for the shadows and one for the highlights in OKLab, with
  a balance for where they meet,
  faded out at pure black and paper white; the paper's tint multiplies.
- All live in `rx-develop`, 16 bits in and out, so glitchRx can have them.

## Measured before building

- **Filters and films.** Kodak's Wratten tables (8, 21, 25, 58, 47) with Tri-X's
  published sensitivity give filter factors near Kodak's own: 2.3 for 2 (8), 9.7
  for 8 (25), 5.4 for 6 (47); 9.5 for 6 (58) is the worst. A yellow filter does
  much less than the options page guessed. Ortho is Ilford Ortho Plus. Infrared is
  past what a photo holds: an imitation. Sources: Kodak's Wratten booklet
  (pacificrimcamera.com/rl/03844/03844.pdf), F-4017 for Tri-X, Ilford's data sheets.
- **Toners.** Measured colors were found for sepia only (US patent 6,479,225).
  Selenium, platinum and cyanotype are by eye, to be checked against real prints.
  The page's platinum and cyanotype also lifted the blacks, which no slider showed:
  dropped. Its warm and cream papers were about twice as yellow as that patent's
  prints: softened.
- **Paper grades** follow Ilford's exposure ranges for Multigrade IV RC.
- **How gray is gray.** Gray scans kept as RGB reach an OKLab chroma of 0.013; the
  palest color photos (fog) start at 0.024. The limit is 0.016. A strongly toned
  scan counts as color.
- **Sharpening real grain** (a 35 mm and a medium format scan). At the default
  radius it mostly sharpens the grain: up 16 to 20%, edges 2 to 3%. Radius 2.5 with
  noise at 30 is the other way round: edges up 16 to 21%, grain down a third or
  more. Noise at 20 alone takes out about half the grain and leaves edges be.
  Nothing in the step had to change.
