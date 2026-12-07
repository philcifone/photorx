// Vite config for the photoRx web GUI (adapted from glitchRx).
//
// `npm run build` writes dist/, which build.rs in crates/photorx embeds into
// the binary. `npm run dev` serves the UI with hot reload on :5174 and
// proxies /api to the development server (`just serve`, port 7979).
import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

const api = process.env.PHOTORX_API ?? 'http://127.0.0.1:7979';

export default defineConfig({
  plugins: [svelte()],
  build: {
    target: 'es2022',
    // Browsers to build CSS for; the minifier adds the vendor prefixes
    // (Safari's -webkit-backdrop-filter) itself. See glitchRx's note.
    cssTarget: ['chrome111', 'firefox113', 'safari16.2', 'ios16.2'],
    // Fonts as files, not inlined data URIs.
    assetsInlineLimit: 0,
  },
  server: {
    host: '0.0.0.0',
    port: 5174,
    proxy: { '/api': api },
  },
});
