# Brief: film looks (0.19.0, phase 4)

Size: big feature. What is planned: ROADMAP, "Film looks". This holds the
problem, the limits, what was found out, and how a look could work. The options
page is `docs/options/film-looks/`.

**Problem.** A saved edit put on another photo does not give the same result.
There is nothing in photoRx that gives a set of photos one character in a tap.

**Moment of use.** Mostly on the phone, after a photo is corrected: try a few
looks, settle on one, turn it down a little, go on to the next photo.

**Done looks like.** One tap gives a photo a look, a slider says how much, and
photos from different light sit together as a set.

**Must keep.**

- Old edits render the same, to the byte.
- A look never touches white balance, exposure, or the black and white points
  the user set.
- Nothing adds grain unasked: a look with grain says so.
- The add tab keeps its column and row.

**Out of scope.** HSL ranges (a brief of their own). `.cube` files. Copying an
edit to many photos. Frames, borders, light leaks. Variants of one look.

**Feel.** Retro first: instant film, faded prints, cool blue and orange. One
general preset each, with a strength.

**Reversible?** The looks and their place, yes. What a look writes into a saved
edit, no: see "How a look goes in".

## The two looks remembered

- **"Polaroid 69 something":** 669 and 690 are both real films, and both were in
  VSCO Film 03 (instant film, 2013), 669 also as "Cold" and 690 as "Warm" and
  "Cold". 669 Cold is the best match for cool blue and orange: blue-green
  shadows, with skin and stone still warm.
- **"S79":** no VSCO preset of that name was found. A guess: Polaroid's Type 79
  (Polacolor Pro 100, 4x5 sheets), whose published curves have blue blacks.
  SX-70 misremembered is the other. Not settled, and it need not be: the two are
  inspiration, not something to copy.

## The looks

Twenty-three, each only today's steps, in `web/src/editor/lib/looks.json`. The names
stand until Phil changes them.

| | Looks |
|---|---|
| Retro | Cold Print, Peel-Apart, Pool Water, Sun-Faded, Shoebox |
| Film | One Hour, Slide Tray, Matinee |
| General | Fresh Paint, White Wall, Late Light, Overcast, Quiet Color, Low Lamp, Art Book, Pale Page |
| Everyday | House Blend, Window Seat |
| By subject | Trailhead (nature), After Hours (night) |
| Black and white | Plain Gray, Bright Print, Hard Print |

- **Peel-Apart** goes between the 669 and 79 curves, much weakened and adjusted
  by eye. **Cold Print** is the by-eye blue-green test, kept as a look of its own.
- **Art Book** is the clear, crisp print of art photography books, after examples
  Phil sent, a little calmer than they are: real blacks, upper tones pushed to
  paper white, texture from Detail EQ. **Bright Print** is the same in black and
  white. **Pale Page** is its high key version, open shadows and pale, even tones,
  still near black to true white.
- Every other look is by eye. Only Hard Print has grain.
- Tried on Phil's fourteen photos: thirteen raws as photoRx develops them, with
  no correction, and one JPEG. After Hours is too strong on daylight photos.

## How it works in the app

- **Looks is a group in the add tab.** Its row shows this photo in each look. Held,
  one shows on the photo itself; a tap adds it, in place of the look before it,
  and closes the tab. Looks do not stack, but one renamed is the user's own group,
  and stays.
- **A look arrives as ordinary steps** in a group named after it, open in the edit
  pane. Every step can be changed or removed; the group's opacity is the strength.
- **Adding to photoRx's own** is adding a recipe to one list, no new code.
- **Quick toggles** (faded, warmer, grain) are left for later.

**Looks of the user's own:**

- **Save as a look** on any group's card, whether it began as a look or not.
- They come first in the row, under Mine, and can be replaced (it asks) and
  removed. photoRx's own cannot; a changed one is saved under a new name.
- A look holds its steps and strength. A mask on a step is left out, as it was
  drawn for one photo. White balance and exposure are kept if they are in the
  group, and the card says so.
- One text file each in the data folder, a recipe as `.phrx` holds it. No database
  change. glitchRx's preset store (`crates/glitchrx-serve`, `presets.rs`: list,
  save, replace, delete, a preset with an unknown step listed with the reason) is
  what the store is copied from.
- photoRx's daily copies are of the database, against damage to it; the looks
  folder is for the user's own backup of the data folder.

## What makes the character

**Published**, from Polaroid's data sheets for Types 669 and 79 (the plots,
traced; densities at the black end and at paper white):

| | Red | Green | Blue | So black is |
|---|---|---|---|---|
| 669, black | 1.70 | 2.19 | 1.76 | violet, and faded |
| 79, black | 1.68 | 2.04 | 1.37 | blue-violet, and faded |
| 669, white | 0.12 | 0.15 | 0.16 | near neutral |
| 79, white | 0.12 | 0.14 | 0.09 | near neutral |

- **Tone:** both are called medium contrast, with a long toe and shoulder.
- **Faded black:** red and blue stop near a density of 1.7 or less, so black
  prints as a dark gray, not as black.
- **Color by brightness:** the three lines part in the shadows and meet in the
  light. This is most of what reads as "instant film".
- **Exposure time and temperature** shift the color too. Polaroid: long
  exposures go blue-cyan, short ones red-yellow.

**By eye:** the blue-green (not violet) shadows of the cold versions, the
warmth kept in skin, all hue moves, and any grain. The curves used literally
come out too violet: a density reading through a filter is not a color match,
and a photo already has contrast that film would add again.

Sources: `125px.com/docs/film/polaroid/669fds.pdf` and `t79fds.pdf`; VSCO's Film
manual for the warm and cool versions; G'MIC's instant film samples, to look at
only. No look is fitted to another company's preset or its samples.

## Can today's steps make them

Yes. Tried with the real engine on fourteen photos: Curves (its red, green and blue
tabs) carries the tone, the fade and the color by brightness; Hue EQ moves the
colors.

- **HSL ranges are not needed first.** The looks use Hue EQ, a smooth curve round
  every hue, and leave HSL and its fixed ranges alone.
- **Neutrals EQ is not enough for the tint:** it stops at colors, where film
  tints everything. The Curves tabs do.
- **Grain, Vignette, Vibrance, Gray Mix, Print and Toning** cover the rest.
- **Missing, and not needed:** halation (the red glow round lights on film),
  which would suit the night look.

## The same from photo to photo

- **Correct first, then the look.** The look goes last, on a picture whose white
  balance and exposure are already right.
- **No correction inside:** no white balance, exposure, Levels or Dehaze.
- **Broad, gentle moves:** hue curves with wide shapes, never one aimed at a
  color a single photo had.
- **Tested on the set,** the near-gray photo above all: it shows any tint.
- What it cannot do: rescue a photo that was not corrected. An orange tungsten
  photo stays orange under a cool look.

## How a look goes in

| | Ordinary steps in a group | One Look step |
|---|---|---|
| Strength | the group's opacity, there today | a new slider, which could pass 100 |
| Changing it | open the group, every step is there | only what the step offers |
| Saved edits | nothing new | a new step; older photoRx refuses the edit |
| Old looks | an edit holds its own numbers | every look ever shipped is kept, by version |
| The stack | more rows, folded in the group | one row |

Chosen: the group. A look changed in a later release never changes an edit
already made. Its costs: a step is in one group only, so a look cannot sit
inside another group, and strength stops at 100.

## Names

The names are Phil's. Film and company names (Polaroid, Kodak, Portra, Fuji,
Velvia) are trademarks. Describing a look as inspired by one is common; naming a
preset after one can suggest a license, in a public app. Plain names avoid it. A
number alone (669) is weaker as a mark, but still points at the film.

## The states

- A gray photo or scan: color looks do little but tint it.
- A look on a photo that has one: replaced, not stacked.
- A look whose steps were changed by hand, then another chosen.
- A look over a mask, a Collage or a smush; joining its steps renumbers named
  masks and pieces (`rx-ui`'s `joinLists`).
- Phone: small pictures of each look on this photo, and how long they take.
