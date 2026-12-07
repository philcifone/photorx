# Contact sheet fonts

The fonts a contact sheet's heading and subheading can be set in (SPEC
D-75). They are built into the `photorx` binary (`src/sheet/font.rs`) and
embedded in each sheet as subsets. Each is the project's own static
Regular TrueType file, unchanged, under the SIL Open Font License 1.1; the
license for each is in `licenses/`.

| File | Font | Source |
|---|---|---|
| `YoungSerif-Regular.ttf` | Young Serif | github.com/google/fonts, `ofl/youngserif` (upstream github.com/noirblancrouge/YoungSerif) |
| `Outfit-Regular.ttf` | Outfit | github.com/Outfitio/Outfit-Fonts, `fonts/ttf` |
| `SourceSerif4-Regular.ttf` | Source Serif 4 | github.com/adobe-fonts/source-serif, branch `release`, `TTF` |
| `EBGaramond-Regular.ttf` | EB Garamond | github.com/octaviopardo/EBGaramond12, `fonts/ttf` |
| `LibreBaskerville-Regular.ttf` | Libre Baskerville | github.com/impallari/Libre-Baskerville, `fonts/ttf` |
| `Fraunces72pt-Regular.ttf` | Fraunces (72 pt optical size) | github.com/undercasetype/Fraunces, `fonts/ttf` |
| `WorkSans-Regular.ttf` | Work Sans | github.com/weiweihuanghuang/Work-Sans, `fonts/ttf` |
| `Inter-Regular.ttf` | Inter | github.com/rsms/inter, release 4.1, `extras/ttf` |
| `IBMPlexSans-Regular.ttf` | IBM Plex Sans | github.com/IBM/plex, `packages/plex-sans/fonts/complete/ttf` |
| `CourierPrime-Regular.ttf` | Courier Prime | github.com/google/fonts, `ofl/courierprime` |

Fetched 2026-12-06. Source Serif ("Source"), Libre Baskerville and IBM
Plex ("Plex") have Reserved Font Names, so these files must stay as they
are: a font changed here (instanced, subset, merged) would need a new name.
Subsetting into a PDF at run time is embedding, which the license allows.
