# Brief: opening a `.snrx` (in 0.16.1)

Size: feature. It adds a reader for a file format and writes none; there
are no new screens. Phil decided (2026-12-19) to skip the options round:
the tag is the existing project tag, reading SNRX. Sources: scanRx SPEC
6.1 and scanRx's `docs/briefs/project.md`, "For photoRx". Behavior now
lives in SPEC 15.5.

**Problem.** scanRx saves one `.snrx` per frame into the library.
photoRx skipped the extension, so a folder holding only `.snrx` files
had no photos, and the tree hid it: no chevron for
`filmscans/test`.

**Moment of use.** A roll is scanned in scanRx, then culled and edited
in photoRx, mostly on the phone.

**Done looks like.**

1. A `.snrx` is a photo. The grid and loupe show its converted
   `preview.jpg` (nothing else of the frame). Its folder shows in the
   tree, and culling works on it as on any file.
2. It wears the SNRX label, on by default like GLRX and PHRX, and never
   stacks. scanRx's Both output (with File set to JPEG) shows a frame as
   two cells, the `.snrx` and its JPEG.
3. Edit opens `positive.tif` (16-bit sRGB) as the original, at 16 bits.
   `negative.tif` is never read and a `.snrx` is never written. Saving
   works as for any photo; as a project, the positive is the original,
   named for the frame.
4. The info panel shows the frame's facts, read-only: the scan (dpi and
   the frame's size) or the file it was made from, the film, the
   conversion's settings, and the scanRx that wrote it.
5. A project from a positive over 1 GB (4x5) is refused with a clear
   message; it saves as a picture. Raising that cap later: ROADMAP,
   Later.

**Out of scope.** "Open in scanRx" (scanRx has no desktop app yet);
converting again; `rx-film`; showing loose negatives as positives.
