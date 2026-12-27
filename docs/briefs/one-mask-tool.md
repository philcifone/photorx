# Brief: one mask tool (0.19.0, phase 2)

Size: big feature, for both apps; nearly all of it is in `rx-ui`. Options
round: `docs/options/one-mask/index.html` (serve `docs/options`, open
`/one-mask/`), eight questions, picked: A in all. The trash can is a key; the
first answer to a rename has Done's check. How it works now: SPEC 15.2.

**Problem.** There are two kinds of mask, and which one you have depends on how
you got it. A Collage's outlines go into Masks by themselves; a step's own mask
only if it is saved there. So the Masks card turns up on some photos and not
others, and a mask made for one step has to be found, saved and linked before
another can use it.

**Moment of use.** On the phone, mid-edit: the truck is masked for Exposure, and
Vibrance should touch the same truck. Or before any step: outline the subject
first, then decide what to do with it.

**Done looks like.** Every mask made is in Masks, wherever it was begun. Any step
takes one from there in two taps. One screen makes and changes them all.

**Must keep.**

- A step's mask tools stay on its card, about as they are.
- Old edits open and render the same.
- Leaving mask mode keeps the work; one finger draws, two zoom.
- A mask in use is never removed under the steps that use it.

**Out of scope.** Masks shared between photos. New kinds of part. Masks on the
raw settings, the frame or the crop.

**Reversible?** The screens, yes. Question 5 A changes the saved format.

## Assumed, unless Phil says otherwise

- **A step's mask from an older edit** joins Masks the first time it is opened
  to change, not on opening the photo: looking at an edit never rewrites it.
- **A group's mask** works as a step's does.
- **A mask is named after its step** (Exposure, then Exposure 2), and keeps the
  name if the step is renamed or goes.
- **A mask nothing was drawn in** is dropped on Done, as now.
- **"Quick mask" goes** as a term and as a key: there is only one kind.
  Making a step its own copy is question 4.
- **Copy and paste of parts** stays.
- **Smushed steps** count as users of a mask, as now.

## The format (question 5)

The engine reads color and brightness parts of a listed mask from the original
photo, whatever the part says. New parts start on the original anyway; the
switch "Read the original photo" turns that off, and a listed mask does not
show it today. If every mask is listed:

- **5 A, the switch stays:** `glitchrx-core` honors it in a listed mask. A
  setlist with such a mask needs a new format version; every other one is still
  written as version 15, so older apps go on opening it. A version 15 file's
  listed parts are read as original, which is how they render now. Needs a
  glitchRx release first, then the pin moved here.
- **5 B, always the original:** nothing changes in the format or engine. A step
  mask with the switch off would look different once listed, so it would stay
  with its step.

## Found on the way

- **Masks' thumbnails are gray** when a photo is opened, until the edit changes
  or a mask is opened: their picture is only asked for then. With the card on
  most photos that would show every time. Fix it with the first slice.

## States to cover

- No masks; one; twenty; a name of 60 letters; no steps yet.
- A mask on no step, on one, on five; used by another mask, by a Collage piece.
- Opened from the card, a step, a group, a Collage, Canvas, another mask: Done
  goes back where it came from.
- A step duplicated, deleted, switched off, smushed, pasted into another photo.
- Undo after a rename, a new copy, taking a mask off.
- Raw or not (the Canvas row becomes a card like Steps when there is no Raw
  toolbox); phone, 320 px, desktop; light and dark; keyboard.
- Thumbnails still loading; a mask with no picture yet.

## Slices, once picked

1. The Masks card in its place, the Canvas key, the thumbnails.
2. Every mask made goes into Masks; a step takes one from there.
3. The mask screen: name, what it is on, renaming, taking off.
4. Color and brightness (alone: it may change the format).
5. The confirm key in its other places.

Each is built in `rx-ui` where the piece lives there, so glitchRx gets it with
the next pin.
