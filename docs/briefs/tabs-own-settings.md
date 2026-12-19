# Brief: tabs that keep their own settings (in 0.17.0, built by glitchRx)

Size: feature, close to big: it changes four effects' parameters, so the
setlist and project formats move a version and old ones migrate. No new
screens. glitchRx builds it first (the effects are `glitchrx-core`'s),
tags a release, and photoRx takes the pin and the editor's fields.
Options round: `docs/options/2026-12-19-tabs.html`.

**Problem.** Color balance, Hue and saturation (`hsl`), Curves and Levels
each show tabs: tones, colors, or channels. But a tab only says what the
step targets (`tones`, `range`, `channel`); the values are one set, shared.
Switching a tab moves the edit to the new target instead of opening a
fresh one. Warm highlights and cool shadows take two Color balance steps;
a red curve and a contrast curve take two Curves steps. Hue EQ (photoRx's
own) already works the way the tabs suggest: each tab keeps its curve, and
a dot marks a changed tab.

**Moment of use.** Editing a photo, mostly on the phone: one tool open,
moving between its tabs while looking at the photo.

**Done looks like.**

1. **Each tab keeps its own values.** Switching tabs changes only which
   values the controls show; nothing on the photo moves.
   - Color balance: shadows, midtones, highlights, each with its own
     cyan-red, magenta-green, yellow-blue. Keep luminosity stays one
     switch for the step.
   - Curves: an RGB curve, then one each for red, green and blue,
     applied in that order (as Photoshop's composite and channel curves).
   - Levels: the same four, each with black, white, gamma and output.
   - Hue and saturation: All (a master) and one per color range (reds,
     yellows, greens, cyans, blues, magentas), each with its own hue,
     saturation and lightness. A pixel between two ranges gets a blend of
     the two ranges' values, so neighbors meet smoothly; greys stay
     untouched, as today.
2. **A dot on every changed tab**, as Hue EQ's: the accent dot beside the
   label of a tab whose values are not neutral.
3. **Old setlists, projects and saved edits open as they were made.** An
   old step's values move into the tab it targeted; the other tabs start
   neutral. An old Hue and saturation step that targeted several colors
   at once (`reds+blues`) gives each of them those values. The step's
   effect version goes up and the upgrade runs on reading, in the core
   (setlists, `.glrx`, `.phrx`, photoRx's database) and in the web app,
   as effect upgrades do now. glitchRx says in its CHANGELOG if any old
   render changes at all, and where.

**Decided** (options round, Phil, 2026-12-19: 1A 2A 3A 4B;
`docs/options/2026-12-19-tabs.html`).

- **Several colors selected** in Hue and saturation: one value per
  color, and the selected ones are edited together. No per-combination
  values (six colors would make 63, overlapping with no clear order); a
  second Hue and saturation step covers the rest.
- **A slider over different values** (several selected, set apart) shows
  "mixed", with the values in its help line ("Reds 10, Blues 30");
  dragging it or typing a value sets them all alike.
- **The color row**: All is a rainbow dot at the start of the same row
  of dots, and a changed color gets Hue EQ's dot under it, clear of the
  selection ring (the row is 11 px taller for the marks).
- **Curves** draws the other changed curves faintly behind the open one;
  only the open curve takes touches, and an unchanged curve draws
  nothing, so a plain step looks as it does now.
- **Color balance and Levels**: their tabs as now, each keeping its
  values, with the dot; Keep luminosity stays one switch for the step.
- **No color picker in Hue and saturation.** Picking a color off the
  photo is Hue EQ's job (its pipette puts a point on the curve at that
  color), so the two tools do not overlap.

**Must keep.** The tools' names, places and the look of their controls
(segmented tabs, the color dots, the curve and levels editors). Neutral
by default (D-58). The step's mask, opacity and blend, which stay the
step's, not a tab's. Text values in the setlist that a person can still
read and write by hand.

**Out of scope.** Any other effect with a choice parameter (Hue EQ is
done; the glitch effects' choices are modes, not targets). A per-tab
mask. Copying one tab's values to another. Reordering how the tabs
apply.

**Feel.** Like Hue EQ's tabs: calm, the dot the only news. No new
switches.

**Reversible?** No, not cheaply: it is a format change (each effect's
version, the setlist's), shared by both apps, with a migration. The
layout of the tabs is easy to change later; the parameter shape is not,
so glitchRx decides the names with care and documents them in its SPEC.

**States.** A step with no tab changed (no dots); every tab changed; the
tab open after reopening a photo (the first, as Hue EQ does today; the
first changed one is an option); phone and desktop widths; light and dark; keyboard
(the tabs are a tablist); a screen reader hears "changed" on a dotted tab.
