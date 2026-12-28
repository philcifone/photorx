# Export

photoRx never changes a photo in your library. An export is always a new
file in the export folder you choose (in Settings), and it **never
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

## Sidecars and lists

The sheet's **What** chooses what goes out of the photos in view:

- **Photos**: the files, as above.
- **XMP**: each photo's flag, stars, color, title, caption and keywords as
  an `.xmp` sidecar, the file darktable, Lightroom and digiKam read. They
  are written into photoRx's data folder (`xmp/`, laid out like the
  library), never beside the photos, and only for photos with something
  to say. The sheet gives the line that copies them beside the photos,
  run wherever the library can be written to:

  ```
  rsync -av --ignore-existing <data>/xmp/ <library>/
  ```

  It never replaces a sidecar already there, such as darktable's, so one
  copied before is not updated by it either.
- **List**: the photos as a CSV file (for a spreadsheet) or JSON (for a
  script): path, decisions, title, caption, keywords, date, camera, lens
  and exposure, one row per photo, in the order shown.
- **Sheet**: a contact sheet, a PDF of the photos as the grid shows them
  (a raw and its JPEG once), with their names under them. Choose Letter
  or A4, portrait or landscape, the margin (in millimeters or inches),
  the columns and rows on a page, and the heading at the top of each
  page: the folder's name and the date to start with, your own words, or
  nothing. The sheet shows how big each photo comes out while you choose.

Lists and sheets show **Save as** at the top: the name starts as
`photorx-` and today's date. In the desktop app the file goes to your
Downloads folder (Settings, Downloads, to choose another), and a notice
says where, with **Show in folder**. A name already there is never
replaced: the new file gets `-2`.

Notes are private: they are in neither a sidecar nor a list.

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

The format is one setting for every device. It is blank until you first pick one,
so nothing is saved in a format you did not choose.

A picture also has a **size**: full size, for the web, or a print (4x6, 5x7, 8x10 or
your own) with its dpi. It fits inside that size; nothing is cropped or enlarged.

Download it to the device you are on, or save it to a folder on the server.
**Save over** writes a newer version onto a file photoRx exported itself,
and only if it is unchanged since.

If the export folder is inside your library, exports show up there as
photos of their own, with their own decisions, next to the originals.
