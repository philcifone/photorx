# Export

photoRx never changes your library. The only thing it ever writes is new
files in the export folder you choose (in Settings), and it **never
overwrites** one: a file already there is skipped, and a different one with
the same name is saved as `name-2.ext`.

## The photos in view

The export key in the filter row copies every photo the grid shows (a
folder, a filter, a search) to a folder, as they are, with their sidecars.
Pick, filter to picks, export: the selects of a shoot in one folder, for
another app or to share. In select mode, Export takes just the selected
photos.

Where it can, the copy is a **clone**: on a filesystem that supports it
(ZFS 2.2 and later, Btrfs, XFS), the copy takes no extra space until one
side changes.

## An edited photo

In edit mode, the green Export tab saves the finished picture:

- **JPEG, PNG, TIFF, WebP or AVIF**, at full size (JPEG, WebP and AVIF
  with a quality setting), with your title, caption and keywords inside
  (XMP). TIFF and PNG keep 16 bits.
- **DNG**, for another raw editor: a raw left as it is goes out as its own
  sensor data, losslessly; an edited one goes out finished, as a 16-bit
  linear DNG.
- **A project** (`.phrx`): one file holding the original photo, every step
  and a preview, to open again in photoRx later.

Download it to the device you are on, or save it to a folder on the server.
**Save over** writes a newer version onto a file photoRx exported itself,
and only if it is unchanged since.

If the export folder is inside your library, exports show up there as
photos of their own, with their own decisions, next to the originals.
