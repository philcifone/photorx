# Brief: select mode on a phone (0.6.0)

Size: big feature (a new mode, a changed workflow). Replaces the touch
half of D-51. Desktop stays as it is (Phil, 2026-12-04).

**Problem.** On a phone, a tap selects, and a tap on a selected photo
opens it. Phil keeps selecting when he meant to open, and the grid stays
in a half-selecting state with no clear way in or out. There is no single
place to act on what is selected.

**Moment of use.** Culling on the phone, one-handed, thumb on the lower
half of the screen. Mostly tapping through to the loupe; now and then
gathering a handful of photos to flag, edit or export together.

**Done looks like.**

- A tap opens the photo in the loupe. Always, outside select mode.
- A long press enters select mode, with that photo selected.
- In select mode a tap selects or deselects. Deselecting the last photo
  leaves select mode. So does Done (or back).
- While in select mode, the screen offers what to do with the selection:
  the culling controls (flag, stars, color) apply to every selected photo,
  and actions open them: **Loupe [n]**, **Edit [n]**, **Compare [n]**,
  **Export [n]** (glitchRx later, when the handoff gives a way in).

**Must keep.** Desktop clicks as they are (click, Ctrl or Shift click,
double click opens). Batch culling as now: no confirmation, one undo
takes the whole change back. The filter itself keeps working (what is
shown does not change on entering select mode).

**Out of scope.** Drag to select a run after the long press (Google Photos
has it; a later slice if wanted). Select all. Delete, which photoRx never
does.

**Feel.** Google Photos and iOS Photos: long press to start, a clear
header saying how many are selected, a bar of actions along the bottom.

**Reversible?** Screen behavior only; no saved formats.

## What the actions do

- **Loupe [n]:** the loupe over just the selected photos, in grid order,
  starting at the one pressed last. Swiping stops at the ends. Back
  returns to the grid, still in select mode.
- **Edit [n]:** what Edit does now with a selection (D-51): the selected
  photos as a filmstrip, edited one at a time.
- **Compare [n]:** compare, "winner stays" (D-46), over the selected
  photos.
- **Export [n]:** the export dialog for the selection.

## Options: where the controls go

Phone, portrait. The grid is the middle; the question is the top and the
bottom.

### A. Your sketch: filters turn into batch keys at the top

```
+-----------------------------------+
| Done          3 selected          |   header replaces the top bar
| [Pick][Reject][Clear] *** [colors]|   filter row becomes batch keys
+-----------------------------------+
|                                   |
|            grid                   |
|                                   |
+-----------------------------------+
| Loupe 3 | Edit 3 | Compare | Export|   action bar
+-----------------------------------+
```

- Clear mode signal: the top of the screen visibly changes.
- Reuses the filter row's place and key style.
- Cost: flags and stars are at the top, the hardest reach for a thumb,
  and the same-looking keys mean "show only" in one mode and "set" in the
  other, which invites the mix-up we are fixing.

### B. Everything at the bottom, the loupe's cull bar reused

```
+-----------------------------------+
| Done          3 selected          |   header replaces the top bar
| (filter row as it was, dimmed)    |
+-----------------------------------+
|                                   |
|            grid                   |
|                                   |
+-----------------------------------+
| Loupe 3 | Edit 3 | Compare | Export|   action row
| [cull bar: flags, stars, colors,  |   the loupe's own bar (D-31)
|  undo]                            |
+-----------------------------------+
```

- Thumb reach for everything; the cull bar is the one you already use in
  the loupe, so the same keys always mean "set".
- Cost: two rows at the bottom take about 110 px from the grid while
  selecting.

### C. Bottom actions, culling one tap away

```
+-----------------------------------+
| Done          3 selected          |
+-----------------------------------+
|            grid                   |
+-----------------------------------+
| Loupe 3 | Edit 3 | Compare | Cull v|   Cull slides the cull bar up
+-----------------------------------+
```

- The most grid left on screen.
- Cost: batch culling, the most frequent action, takes an extra tap.

**Recommendation: B.** It answers the reason for this change (things
meaning one thing in one place and another elsewhere) by reusing the
loupe's cull bar unchanged, and keeps everything under the thumb.

## States to settle

- Long press feel: about 400 ms, a short vibration on Android (iOS Safari
  has none), the cell sinking slightly as it fires. A finger that moves
  before then scrolls instead.
- iOS shows its own image menu on a long press; it gets switched off for
  grid cells.
- A stack or burst: a long press selects its cover (the whole stack, as
  batch culling does now); in select mode a tap on a burst selects it
  rather than opening compare.
- Rotating the phone, or the filter changing, keeps the selection
  (photos that leave the filter leave the selection, as now).
- Landscape phone: the same layout, the bar one row if it fits.
- Desktop: unchanged, no bar. (A selection there could show the same
  action row later if wanted.)

## Questions for Phil

1. Option A, B or C (or a mix).
2. The words: "Done", "3 selected", "Loupe 3" or "Open 3". Your call.
3. Should Compare be on the bar, or only Loupe, Edit and Export?

## Slices

1. Long press into select mode, tap to toggle, last one out, header with
   Done. The loupe opens on a plain tap.
2. The action row: Loupe, Edit, Compare, Export on the selection.
3. Batch culling at the bottom (the chosen option).
4. Docs: SPEC D-51, CHANGELOG, VOCAB.
