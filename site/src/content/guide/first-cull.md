# Your first cull

**Culling** is going through a shoot and deciding what to keep. photoRx
gives every photo three kinds of decision, all independent of each other:

- a **flag**: pick, reject, or neither;
- a **rating**: none to five stars;
- a **color label**: red, yellow, green, blue or purple, meaning whatever
  you want them to mean.

None of them changes your photos. They live in photoRx's own database, and
a reject is a mark, never a delete.

## Add your library

At the first start photoRx asks for your photography folder. Choose the main one,
the folder all your photos are in, and leave out any folders you don't want before you
press Add.

Folders inside it can be libraries too, such as one for a client or for scans. They
share the main library's stars and edits, so a photo you pick in one is picked in the
other. Switch between them in the Libraries menu.

## Import from a card

Put a camera's card in the computer photoRx runs on, and it appears at the top
of the folder list, on every device that is signed in. Opening it mounts it
read-only and reads what is on it:

- **Duplicates:** each photo is compared with the library by its size and its
  contents, not its name. New ones are chosen; ones already in the library, or
  deleted from it before, are not. Choose any of them by hand.
- **The folder:** a date and a name, `2026-12-28_harbor`, in the folder you
  used last. The date is today's, the first photo's, or none.
- **By month:** photos from more than one month can go to a folder for each.
- **The copies** are each read back and verified against the card. Nothing in
  the library is replaced, and nothing on the card is changed or deleted.
  Videos are not copied; photoRx says how many there are.

Once it starts, photoRx takes you to the new folder, and the photos show up
there as they are copied.

If the card comes out or the disk fills up, what was copied is kept, and the
import can carry on. Eject is in photoRx too.

## Open a folder

The folder tree at the left (on a phone, the first screen) is your library
as it sits on disk. Choose a folder and its photos fill the grid, oldest
first. **All photos**, at the top of the list, is the whole library in one
grid.

A RAW and the JPEG the camera saved beside it show as one photo, a
**stack**, and a decision on it applies to both. That is on purpose: they are
the same picture in two files. Only a RAW and its own JPEG do this. A TIFF and
a JPEG you saved from it stay two photos.

Frames shot in a quick run show as one cell, a **burst**, marked with how many
frames it holds; open it to see each frame. Those are different pictures, so
each keeps its own flag and stars.

## Decide

In the grid, a green ring is the **highlight**: the photo the keys act on.
Move it with the arrow keys.

| Key | |
| --- | --- |
| P / X / U | Pick / reject / clear the flag |
| 1 to 5, 0 | Stars, or none |
| 6, 7, 8, 9, Shift+6 | Red, yellow, green, blue, purple |
| Ctrl+Z | Undo |

Hold Shift with a flag or star key to move on to the next photo as well.

Press Space or Enter to open the photo full screen (the **loupe**), and
the same keys work there, with Left and Right to go through the shoot.
Press Z to zoom to 100% and check focus, and C to compare the photo with
the next, side by side: Left or Right keeps the better one, and the next
photo takes the other side, until one is left.

## Many at once

Drag across a run of photos to select them all (hold Ctrl or Cmd to add to
what is selected), or click one and Shift-click another. Ctrl+A selects
everything shown. Then a flag, stars or a color applies to the whole
selection.

On a phone, hold a photo to start selecting, and keep your finger down and
slide to take in a run. Taps then add or remove photos, and the bar at the
bottom flags, stars or labels them all.

## Narrow it down

The filter rows above the grid show only picks, rejects or unflagged
photos, a color, a minimum number of stars, or a keyword. The magnifier
opens [Find](/docs/finding/).

A photo you change so it no longer matches the filter stays in view,
outlined, until you refresh the filter, so it does not vanish while you
are looking at it.

## Then what

[Export](/docs/export/) copies the photos in view to a folder, for
another app or to share. [Edit](/docs/editing/) develops one, without
touching the original.
