# rawler 0.8.0, with fixes

This is [rawler](https://github.com/dnglab/dnglab) 0.8.0 from crates.io, by
Daniel Vogelbacher, Pedro Côrte-Real and the dnglab authors, under the
LGPL-2.1 (`LICENSE`). Its benches, tests, small programs and
sample data are left out, and
`Cargo.toml` is trimmed to match.

rawler's repository has fixes that no release has yet. The ones photoRx needs
are copied in, each marked `photoRx` in the code:

| Upstream commit | What it stops |
|---|---|
| `00c161fa` | a damaged TIFF header asking for up to 32 GB, which ends the whole program |
| `4e1dc07f` | a header that points back to itself being read until memory runs out |
| `958e6265` | one tag listing thousands of sub-headers, each of them read |

Nothing here changes how a good file decodes: rx-raw's golden hashes are the
same as with the published 0.8.0.

It is a path dependency, not a `[patch]`, so glitchRx gets it too when it
takes `rx-raw` from a photoRx tag.

**To drop it:** when a rawler release after 0.8.0 is out, set the version in
`crates/rx-raw/Cargo.toml`, delete this folder and the workspace's `exclude`,
and check the pictures: that release also changes how some raws look.
