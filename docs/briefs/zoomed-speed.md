# Brief: sharpening and noise in real time when zoomed

Phil, 2026-12-05: "are there any performance improvements we can do for
sharpening and noise reduction when zoomed in? like only doing that
section ... these seem to be the more processing heavy effects, and like
they're important to kind of see happen in real time."

## Problem

Sharpening and noise reduction can only be judged zoomed in, and zoomed
in is where photoRx is slowest. While a slider moves, the stage shows
the soft preview enlarged, which shows neither effect. The sharp patch
comes only once the slider stops (150 ms), and the server makes it by
rendering the **whole photo at full resolution** and cutting out what is
on screen. Measured on a 26 MP raw (16 threads):

| Edit | Full-resolution render for one patch |
|---|---|
| Raw Sharpen | 0.40 s |
| Raw Sharpen + Noise | 0.64 s |
| Raw Sharpen + Noise + Color noise | 0.87 s |
| Sharpen step with its Noise | 1.18 s |

A phone's zoomed view shows about 1 to 1.5 MP of a 26 MP photo: about
5%. The other 95% of that work is thrown away.

## Moment of use

Zoomed to 100% or closer on a face, foliage or a sky, on a phone or the
desktop, dragging Sharpen or Noise back and forth to find where grain
gives way to smearing, or detail to crunch.

## Done looks like

Zoomed in, the sharp view follows the slider while it moves (a few
frames a second at least), for the raw's Sharpen, Noise and Color noise
and for the Sharpen step, and the result is exactly what the export
will be there.

## The engine (no choice needed, unless Phil objects)

**Region rendering.** Render only what is on screen, plus a margin wide
enough for the filters reaching into it, at full resolution:

1. **rx-raw** develops a rectangle of the sensor. Its whole-photo
   measurements (rebuilt highlights, Dehaze, noise levels) already come
   from small grids of the whole sensor, so a rectangle gets the same
   numbers as the whole photo. Noise reduction needs a 64 px margin,
   Sharpen a few pixels.
2. **Steps** say what they need: a pixel at a time (Exposure, Curves,
   Hue curves, Vibrance), a margin (Sharpen, its noise, small Detail EQ
   sizes), or the whole picture (Zone EQ's map, Dehaze's measuring,
   glitch steps, large Detail EQ sizes).
3. **The steps before the one being edited are kept** at full
   resolution, rendered once when it starts being edited, so a
   whole-picture step earlier in the list costs nothing while dragging.
   The edited step and those after it run on the rectangle when they
   can; when one cannot, that render falls back to today's whole photo.
4. **The page asks for patches while the slider moves**, one at a time
   (the newest replacing any waiting), instead of only after it stops.

Expected: roughly 20 times less work per patch, so tens of milliseconds
instead of a second. Tests: every tool's rectangle render matches the
same cut from the whole render, pixel for pixel.

## The question for Phil: does the view zoom by itself?

Options (A: no, B: a 100% key, C: a 1:1 loupe while dragging, D: zoom
while dragging). **Decided (Phil, 2026-12-05): A**, built for 0.10.0 ("I
think we should do this performance improvement ... Go ahead"); B can
follow if reaching 100% still feels slow. Phil also noticed the delay on
Exposure and Shadows: every zoomed edit rendered the whole photo, so
every one gains.

## Must keep

- A patch is exactly the export's pixels there (no "draft" quality).
- Fit view, compare, masks and the zoom gestures behave as now.
- glitchRx's shared crates: rx-raw and rx-develop gain functions, none
  change.

## Out of scope

- Faster previews at fit (already about 0.05 s for these tools).
- GPU processing.

## Reversibility

Server and page internals only: no file formats, saved settings or
names change. Easy to undo.
