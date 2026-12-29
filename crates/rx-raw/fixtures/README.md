# Raw fixtures

Downloaded by `just fixtures`, not kept in git (20 to 35 MB each). All
three were first published on raw.pixls.us, whose uploaders release them into
the public domain (CC0); the copies used here are in this repository's
`fixtures-1` release, so no build waits on another site. Tests that need them say "skipped" when they are missing.

| File | Camera | Sensor |
|---|---|---|
| `DSCF0734.RAF` | Fujifilm X100V | X-Trans, compressed |
| `EOS_6D_RAW.CR2` | Canon EOS 6D | Bayer |
| `IMG_20190918_164153.dng` | Google Pixel 3a | Bayer, a phone's DNG |

The address and checksums are in the `fixtures` recipe of the justfile.
Phil's own photos are used only when Phil picks them, one by one: a fixture is
public, with everything its file records (the place it was taken included).

To add or change one: upload it to a new release (`fixtures-2`, not "latest"),
with all the files, and name that in the recipe. The old release stays, for the
commits that use it.
