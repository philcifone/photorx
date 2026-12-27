# Brief: the photoRx site (0.12.0)

Phil, 2026-12-06: "The site is next? ... Just go off king. I trust you.
Build yourself a brief for both 0.12.0 and 0.13.0, then follow them end to
end. Give me the link for the site server when ready, I'll have notes
probably." CI/CD moves to 0.14.0 (same day). So this brief and its calls
are Claude's, for Phil to change; none of it is in the app, so all of it
is easy to change.

Size: big feature (a new site), built in slices.

## Problem

photoRx has no front door. glitchRx has a site (`glitchrx/site`: Astro,
docs and a showcase, plain static files); photoRx's docs are the README,
the SPEC and `docs/hosting.md`, written for development. Someone told
"try photoRx" has nowhere to land.

## Moment of use

A friend or a tester, on a phone, opening a link Phil sent: what is it,
what does it look like, how do I run it. Later, the same person looking
up a key or what Neutrals EQ does.

## Done looks like

`site/` in the repo, as glitchRx's: `just site-dev` serves it on the LAN
(port 4341), `just site` builds plain files into `site/dist`, `just
site-deploy` copies them to a server (`SITE_DEST`), as glitchRx's
`docs/hosting.md` section 9 describes. A front page (what it is, what it
looks like, how to run it), a docs section written for people using
photoRx, and What's new from the CHANGELOG.

## Decided

1. **The family look, the family code.** glitchRx's site is the model: its
   layout, top bar with the hanging tabs (name tab left, the green tab
   right, "Host it"), doc lists in iOS-style groups, colors, fonts and
   build. Copied, not shared (the shared UI package is "Alongside" on the
   roadmap); noted in both CHANGELOGs as the app's copies are.
2. **Phil's own photos**, since 0.18.0 (generated landscapes before). He
   gathers them; `site/scripts/demo-library.py` lists the ones used, and the
   screenshots are of photoRx running on copies of them
   (`site/scripts/screenshots.mjs`, by a headless browser). Only the
   screenshots and two wide pictures are published, and only once he has seen
   them: no faces, plates, house numbers or places by GPS. Bursts and
   RAW and JPEG pairs are left out until that feature is worked out.
3. **What the front page says**, in this order: the name over a picture;
   one line ("Cull, sort and develop your photo library from any device on
   your network"); the docs; a tour of six things it does, each with a
   screenshot (Cull, Find, Look closely, Develop, Raw, Collage); "Host it yourself" (how to
   get it on each system). A heading and one line for each thing, no more.
4. **Docs for readers, not developers**: Install, Your first cull, Keys
   and gestures, Finding photos, Editing (the tools, in plain words), The
   Raw toolbox, Keywords and metadata, Export, Hosting, Glossary, FAQ,
   What's new (the CHANGELOG itself). Written for the site in
   `site/src/content/guide/`; What's new is read from `CHANGELOG.md` so it
   never falls behind.
5. **No domain, no deploy yet.** The site builds and serves on the LAN;
   where it is hosted, and under which name, are Phil's calls (CI/CD,
   which would deploy it, is 0.14.0). `just site-deploy` is there for when
   he decides, as glitchRx's.

## Must keep

- Nothing loaded from other hosts: fonts self-hosted, no analytics, no
  embeds (the app's own rule, SPEC 2, carried to the site).
- The site never needs the app running to build.

## Out of scope

- Hosting, a domain, CI/CD (0.14.0).
- A blog, comments, search on the site.

## Slices

1. The skeleton: Astro, layout, top bar, styles, 404, docs routing.
2. The demo library and the screenshots.
3. The front page.
4. The docs.
5. `just` recipes, README pointer, CHANGELOG, VOCAB.

## Reversibility

Easy: a folder of its own; nothing in the app changes.
