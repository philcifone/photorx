# Brief: import a card or a shoot

Size: big feature (a new way in, a new screen, and an exception to the first
invariant). Picked from `docs/options/card-import/`: A throughout, with the top bar's green
tab as Import at a card. The exception is approved, with one sentence more
(mounting); it lives in SPEC section 2. How it works now: SPEC 9.1.

## The brief

**Problem.** Photos get into the library outside photoRx: a file manager, a
folder made by hand, a guess at which ones were copied last time. photoRx
starts only once they are there.

**Moment of use.** Home from a shoot, the card goes into the computer that
runs photoRx. Phil is at that computer, or on the sofa with the phone.

**Done looks like.** The card shows up in photoRx by itself. What is new is
already chosen. One press copies it into a folder named for the shoot, every
copy is checked, and the new photos are open, ready to cull.

**Must keep.**

- The index follows the disk. Import copies files and stops there: the scanner
  finds them as it finds any new file, and no photo exists only because Import
  said so.
- Nothing on the card is changed or deleted, ever. There is no "delete after
  import" and no formatting.
- Nothing in the library is overwritten.
- Copying files in by hand works as well as it does today.

**Out of scope.** Photos that are on the phone itself (that is an upload, over
the network, and a feature of its own). Cameras over USB cable (they speak PTP,
not files). Two copies at once to a backup disk. Presets or keywords applied on
import. Renaming files already in the library.

**Feel.** Export, turned round. Not Lightroom's import screen.

**Reversible?** The screens are. The folder and file names are not: they are on
the disk for good. So they start from what Phil already does
(`2019-09-20_cars_penn`).

## The card is in the computer running photoRx

photoRx reads the card from its own computer, so the phone is a remote control:
it shows the card's photos, chooses and starts, and the copy runs card to disk
without passing through the phone. The phone can be locked or leave the house.
Two things follow:

- A card put into the phone, or into another computer, is not seen.
- A photoRx on a server in a cupboard needs the card in that server. Where its
  library is mounted read-only (`docs/hosting.md`), Import is off and says why.

**Found by itself:** a removable drive that is mounted and has a `DCIM` folder,
which every camera makes (the DCF standard). On Linux those are under
`/run/media/<user>` or `/media/<user>`; on a Mac, `/Volumes`. Any other folder,
such as a shoot copied to the desktop, is chosen in the folder browser, which
goes only where it may today (home, and the places added at the computer).

This widens what a signed-in phone can see: a mounted card, without anyone at
the computer allowing that drive first. Only photos on it are listed or shown.

## The exception, for Phil to approve

To go into SPEC section 2, under invariant 1:

> **Import adds files.** When the user starts an import, photoRx may make new
> folders and new files under the library, in the folder the user chose, copied
> byte for byte from the card or folder the user chose. It never replaces,
> renames or changes a file that was there. While a copy is being made it has a
> hidden name of photoRx's own (`.photorx-import-*`); it gets its real name only
> once it is complete and checked, in one step that fails if the name is taken.
> Those hidden files are the only ones in the library photoRx may rename or
> delete. The source is opened read-only: nothing on it is written, renamed or
> deleted. Ejecting unmounts it and does nothing else.

And to invariant 2:

> Import is a way to copy files, not a way into the index. A copied file is
> found by the scanner like any other, and one copied by hand is its equal.

CLAUDE.md's one-line version: "and new files an import copies in, never
overwriting; the card is only read".

Tests to hold it: the source is byte-identical, with the same times, after an
import, a cancelled one and a failed one; so is every file that was in the
library; two imports at once cannot take one name; a read-only library refuses.

## How it works underneath

- **New or already here.** The size first, then the fingerprint, only for the
  sizes that match: the same test that follows a moved file. Wherever it is in
  the library and whatever it is called, it counts as here. photoRx also
  remembers photos that have since left the library, so one that was deleted
  after culling can be told from one never seen.
- **Pairs stay pairs.** `DSCF0042.RAF` and `.JPG` stack because their names
  match. If either name is taken, both get the same number (`DSCF0042-2`). A
  photo's `.xmp` comes along.
- **Checking.** The bytes are hashed (BLAKE3) as they are read from the card;
  the copy is flushed to the disk, read back and hashed. Only a match gets its
  real name. The read-back is asked to come from the disk rather than memory,
  which some file systems, ZFS among them, do not promise.
- **No half photos.** The scanner skips hidden files, so a copy in progress is
  never indexed or shown.
- **The disk's room** is checked before starting, and a gigabyte is left free.
- **One at a time,** on the server, as an export is: closing the page changes
  nothing, and any device can see it or stop it.
- **What is not copied is said.** Videos, and files photoRx cannot read, are
  counted before and after, so a card is not wiped believing it is all home.

## Questions, each with its options on the page

1. Where Import lives. Recommended: A, the card is in the folder list.
2. Choosing photos. Recommended: A, the grid by day, new ones chosen.
3. Folders. Recommended: A, one folder for the shoot.
4. File names. Recommended: A, as the camera named them.
5. When something goes wrong. Recommended: A, keep what is checked, carry on.
6. Afterward. Recommended: A, offer both, do neither.
7. Videos: a switch, off, or never. Recommended: a switch, off.
8. The exception above: yes, or what to change.

## States

- **No card:** no row, no empty box. The folder way in is still there.
- **A card with nothing new:** says so; everything can still be looked at.
- **Reading the card:** the days fill in as they are read; copying can wait for
  it or not.
- **Two cards:** a row each, by the drive's name.
- **Library read-only, or no room:** said before choosing, not after.
- **Copying, stopped, card pulled out, disk full, a copy that does not match,
  done:** all drawn on the page.
- **A camera with a wrong clock:** its days are wrong too; the folder's date can
  be typed over.

## Slices, once picked

1. The copier alone, with the exception's tests: no screen.
2. Finding a card and listing it, new or already here.
3. The page: choosing, the folder, copying, progress.
4. The failures, carrying on, and eject.
5. Import a folder.
