# photoRx site

The docs and tour site, built with [Astro](https://astro.build), copied
from glitchRx's (`glitchrx/site`) so the two look and work alike. It is
plain static files once built: no server code, no tracking, nothing loaded
from elsewhere. Brief: `docs/briefs/site.md`.

## Working on it

```sh
npm install        # once (or `just site` from the repo root)
npm run dev        # http://0.0.0.0:4341, rebuilds as you edit
npm run build      # the finished site in dist/
npm run preview    # serve dist/ on port 4341, to check a build
npm run check      # type check (part of the repo's `just check`)
```

## What is where

- `src/pages/index.astro`: the front page.
- `src/content/guide/*.md`: the docs, written for people using photoRx.
  Which file becomes which page is `DOCS` in `src/content.config.ts`;
  What's new is the repo's own `CHANGELOG.md`.
- `src/layouts/Base.astro`, `src/styles/site.css`: the top bar, footer and
  look, glitchRx's. Keep them in step with glitchRx's site.
- `src/assets/`: the two wide pictures (behind the name, behind "Host it
  yourself").
- `../docs/images/*.webp`: the screenshots, shared with the README.

## The pictures

The photos are Phil's own, and every screenshot is photoRx running on a small
library of them. The photos stay out of the repo; only the screenshots and the
two wide pictures (his `MC1021-2-1-edit.phrx`, and
`_MG_6148`, edited, cropped to 2400 x 1000, their metadata removed) are in it.
The first is darkened toward its foot, as the name over it shows inverted.

- `scripts/demo-library.py` lists the photos and copies them from a folder of
  his into `demo/photos`, in folders by year and shoot. Nothing private may
  show in one: no faces, license plates, house numbers or GPS position.
- `scripts/screenshots.mjs` marks some of them (picks, stars, keywords) and
  takes the screenshots with a headless browser. `scripts/edits/` has the
  edits it gives two of them. The Collage one needs its edit
  in `demo/collage.json`, and is left as it was without.

`just site-shots` (from the repo root, with `CHROME` set to a Chromium or
Chrome binary) does it all: builds photoRx, copies the library from
`DEMO` (`~/Pictures/phrx-demo`) into `site/demo/` (gitignored), serves it on 127.0.0.1:7981 with its own data
folder, and saves the screenshots. Run it after a change to how photoRx
looks.

## Deploying

`just site-deploy` builds and copies `dist/` with rsync to `SITE_DEST`
(`user@host:/path/`), as glitchRx's. Any web server that serves static
files will do; serve `404.html` for missing paths.
