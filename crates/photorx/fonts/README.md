# Contact sheet fonts

The fonts a contact sheet's heading and subheading can be set in are the ones
text is (`glitchrx-core`'s `fonts/`, with their licenses), and one more, here.
They are built into the `photorx` binary (`src/sheet/font.rs`) and embedded in
each sheet as subsets.

| File | Font | Source |
|---|---|---|
| `IBMPlexSans-Regular.ttf` | IBM Plex Sans | github.com/IBM/plex, `packages/plex-sans/fonts/complete/ttf` |

Fetched 2026-12-06; the license is in `licenses/`. IBM Plex ("Plex") has a
Reserved Font Name, so the file must stay as it is: changed (instanced, subset,
merged), it would need a new name. Subsetting into a PDF at run time is
embedding, which the license allows.
