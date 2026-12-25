# Brief: black and white (0.18.0, part 3)

Size: big feature. Options round: `docs/options/black-and-white/index.html`
(serve `docs/options`, open `/black-and-white/`), seven questions, not picked
yet. What is planned: ROADMAP, "Part 3". This holds the problem, the limits,
and what the engine needs.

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

Phil is still reviewing it; no picks yet. So far:

- Not happy with how some of the controls are laid out. Which ones: ask.
- **By hand** should perhaps be the default, not folded away. It is in two
  places: the color sliders in Gray Mix, and the two colors in Toning.

Next: a second round of the page with by hand open first and the filters and
small prints as quick starts beside it, in two or three layouts.

## The states

- A gray photo: no color-into-gray step on offer. If an edit has one, it shows
  and does no harm.
- A color photo turned gray by a step counts as gray after it.
- A scan with a slight cast counts as gray; a color photo with little color
  does not. "Show color tools" overrides both.
- A mask on the toning alone; a toner over a part of the picture.
- Phone: eleven faders in 330 points, dragged anywhere in the field.

## The engine

- **Zones** are equal steps of CIE lightness: 0 black, V middle gray (18%),
  X paper white. Zone EQ's run over 8 stops of light, so the two scales
  differ. What is shared is the edge-aware map of areas
  (`rx-develop`, `local.rs`), so texture inside a zone stays.
- **Paper grade** is an S-curve about zone V. Grade 2 is the straight line,
  higher is steeper and lower flatter, in halves. Zones first, then grade.
- **Color into gray** weighs linear red, green and blue: the filter's share,
  then the film's (ortho is blind to red; infrared can only be imitated from a
  color photo). Then each hue up or down by its chroma.
- **Toning** is a color for the shadows and one for the highlights in OKLab,
  faded out at pure black and paper white; the paper's tint multiplies.
- All live in `rx-develop`, 16 bits in and out, so glitchRx can have them.

## Before building

- The page's filters, films and toners are guesses by eye. Look up published
  transmission curves (Wratten 8, 21, 25, 58, 47) and film sensitivities, and
  check toners against real prints.
- How gray is gray: measure Phil's scans and near-gray color photos.
- Sharpen and noise reduction on real grain.
