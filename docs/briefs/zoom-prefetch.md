# Brief: zoom prefetch, and the shared web package `rx-ui` (in 0.17.0)

Size: feature, with nothing new on screen: no layout, so no options
round. The one hard-to-undo part is `rx-ui` itself (a public repo and
its tags); the rest is code behind the zoom. Source: ROADMAP, "Zoom:
prefetch around the view" and "The shared crates and UI package".

**Problem.** Zoomed in, only the part on screen is sharp. Pan, and the
newly shown edge is the soft preview enlarged until the view holds still
for 150 ms and a new patch comes back. Panning around a face or a sky
to judge Sharpen or Noise is a stutter of soft and sharp.

**Moment of use.** On the phone, zoomed to 100% after an edit, pushing
the picture around with one finger to check the whole frame.

**Done looks like.**

1. The first zoom is exactly as quick as now: one patch, the part on
   screen, asked for the same way.
2. As soon as that patch is current, the tiles around it render in the
   background, nearest first, out to half a screen each side (about four
   times the pixels on screen), one at a time. After an edit they wait
   until it is 300 ms old, since a slider may still be moving and a tile
   rendering then would slow its next frame.
3. Panning shows tiles already made. When the view settles, it asks only
   for the part of the screen still missing (one request, the box around
   the missing tiles), then the background tiles start again from the
   new middle.
4. Any edit, a new zoom or leaving the zoom stops the background tiles
   at once. An edit drops them (they show the old edit); a zoom past
   100% keeps them, since every zoom from 100% up shows the same pixels.

**How it works (standard practice, named).**

- **Map tiles** (as in slippy maps and Deep Zoom): a fixed grid over the
  picture at each zoom level, keyed by level, column and row, so a tile
  made once is found again by any later view at that level. Tiles are
  512 screen pixels square: big enough that a filter's margin and a
  request's overhead stay small next to the tile, small enough that one
  renders in tens of milliseconds.
- **Level** = screen pixels per photo pixel, at most 1 (the server never
  enlarges). 100% and closer is one level; a pinch below 100% starts its
  own.
- **Priority by the client.** The browser holds the queue: the on-screen
  request goes first in its own lane, as now; background tiles go one at
  a time, nearest the middle first (ordered by distance, as map viewers
  do), and are cancelled by a generation number plus an `AbortController`.
  The server needs no change: a tile is an ordinary patch request
  (`POST /api/photos/{id}/preview` with `crop`), so it uses `edit::part`
  or the kept full render exactly as the screen does. An abort cannot
  stop a tile the server is already rendering; one tile at a time keeps
  that to one tile's work.
- **A bounded cache** (LRU) of tiles in the page, their blob URLs revoked
  when dropped, so a long session does not grow memory.
- **Tests** for the grid math, the ordering and the cancelling, in
  `rx-ui`, as photoRx's `lib/*.test.ts` are now.

**`rx-ui`: the shared package.**

- **Its own repo**, `~/coding/rx-ui`, later `github.com/philcifone/rx-ui`,
  GPL-3.0-or-later like both apps. SemVer from 0.1.0, tags `vX.Y.Z`, a
  CHANGELOG, a `scripts/check.sh` gate in the family's style (types,
  tests).
- **Source, not a build.** It ships TypeScript (and later `.svelte`)
  files; each app's Vite compiles them, as it compiles its own. One
  entry per piece in `exports` (`rx-ui/tiles`), so an app takes only what
  it imports. No build step to keep in step. This is the calculated risk:
  it relies on both apps using TypeScript and Vite, which they do; if one
  ever does not, switch to `svelte-package` (compiled JS and types).
- **No framework in the shared logic.** The tiles are plain TypeScript
  (grid, queue, cache) with no Svelte state; each app wires them into its
  own store and stage, since photoRx's `ZoomStage` and glitchRx's
  `Preview` differ. Svelte components come later, a piece at a time.
- **Pinned to a tag, as the Rust crates are.** At release, `web/package.json`
  names `"rx-ui": "github:philcifone/rx-ui#v0.1.0"` (npm's git
  dependency, in the form npm writes it; the lockfile records the
  commit). The lockfile says `git+ssh`, but for a public GitHub repo npm
  falls back to HTTPS: a clean `npm ci` with SSH turned off installs it.
  The fetch happens at build time (`npm ci`), never at run time.
- **While developing: a local path.** A branch that changes `rx-ui`
  names `"rx-ui": "file:../../rx-ui"` (npm links the working copy, so an
  edit there shows at once in the dev server, as Cargo's `path` would).
  Vite is told to allow that folder and not to pre-bundle the package.
  The gate warns while the path is in; the release runbook gets a step:
  tag `rx-ui`, then pin the tag. A branch with the path cannot merge,
  since CI and the package build have no `../../rx-ui`.
- **The order for a shared change:** change `rx-ui` and photoRx together
  (photoRx on the path) until Phil approves; tag `rx-ui`; pin the tag on
  the photoRx branch; merge. glitchRx later takes the same tag.

**Must keep.** The first zoom's speed and sharpness; the live patch while
a slider moves (SPEC, zoomed-speed); compare, masks, retouch and the
gestures as now; no network calls at run time.

**Out of scope.** Tiles for the original while comparing (the patch
stays as now); tiles for the sharp picture at fit; levels other than the
one on screen; stopping a render on the server; glitchRx's side (it
takes the tag, with notes, after photoRx ships it).

**Reversible?** The prefetch, yes: one switch in the code turns it off.
`rx-ui` on GitHub is public once pushed and its tags are pinned by
releases; creating the repo and the first tag wait for Phil.
