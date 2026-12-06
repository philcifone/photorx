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

## No real photos

Every picture on the site is generated, and every screenshot is photoRx
running on a generated library:

- `scripts/demo-library.py` paints landscapes (skies, ridges, water, town
  lights) from gradients and noise, with camera data in their EXIF so Find
  has cameras, lenses and years to show. `--band` paints the two wide
  pictures in `src/assets/`. Seeded: the same pictures every run. Needs
  numpy and Pillow.
- `scripts/screenshots.mjs` marks some of them (picks, stars, keywords) and
  takes the screenshots with a headless browser.

`just site-shots` (from the repo root, with `CHROME` set to a Chromium or
Chrome binary) does it all: builds photoRx, makes the library in
`site/demo/` (gitignored), serves it on 127.0.0.1:7981 with its own data
folder, and saves the screenshots. Run it after a change to how photoRx
looks.

## Deploying

`just site-deploy` builds and copies `dist/` with rsync to `SITE_DEST`
(`user@host:/path/`), as glitchRx's. Any web server that serves static
files will do; serve `404.html` for missing paths.
