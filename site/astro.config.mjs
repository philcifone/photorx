// The photoRx docs and tour site (0.12.0, docs/briefs/site.md). Static:
// `npm run build` writes plain files to dist/, which any web server can
// host. It lives in the app's repo so the docs change in the same commit as
// the code. Copied from glitchRx's site (site/astro.config.mjs).
import { defineConfig } from 'astro/config';

export default defineConfig({
  // Dev server on the LAN, like the app's (see CLAUDE.md). glitchRx's site
  // takes 4340, so this one takes the next port.
  server: { host: '0.0.0.0', port: 4341 },
  // No telemetry, no prefetching from other hosts: a quiet static site.
  devToolbar: { enabled: false },
  // Code blocks: colors for both looks (the docs page picks by the
  // system's). One theme alone, a dark one, was pale text on cream.
  markdown: { shikiConfig: { themes: { light: 'github-light', dark: 'github-dark' } } },
  // Astro's cache (encoded pictures) kept out of node_modules, which
  // `npm ci` wipes; gitignored. As glitchRx's.
  cacheDir: './.cache/astro',
  vite: {
    // The screenshots live in ../docs/images, shared with the README; the
    // dev server may read files there, and web/package.json (the version).
    server: { fs: { allow: ['..'] } },
    build: {
      // The browsers to build CSS for; the minifier adds the vendor
      // prefixes these need (Safari's -webkit-backdrop-filter). See
      // glitchRx's config for why the source writes only the standard one.
      cssTarget: ['chrome111', 'firefox113', 'safari16.2', 'ios16.2'],
    },
  },
});
