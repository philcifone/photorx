// Content collections: the folders the site reads at build time.
//
// The docs: Markdown files in the repo, so a change to the app and to its
// docs land in the same commit. Each maps a file (from the repo's root) to
// the page it becomes (/docs/NAME/); its first heading is the page's
// title. Most are written for the site, in site/src/content/guide; What's
// new is the repo's CHANGELOG.md itself. The repo's SPEC, VOCAB and
// docs/hosting.md are for development; the site has its own versions for
// readers. As glitchRx's site's content.config.ts.
import { defineCollection } from 'astro:content';
import { glob } from 'astro/loaders';

export const DOCS: Record<string, { file: string; title: string }> = {
  install: { file: 'site/src/content/guide/install.md', title: 'Install' },
  'first-cull': { file: 'site/src/content/guide/first-cull.md', title: 'Your first cull' },
  keys: { file: 'site/src/content/guide/keys.md', title: 'Keys and gestures' },
  finding: { file: 'site/src/content/guide/finding.md', title: 'Finding photos' },
  editing: { file: 'site/src/content/guide/editing.md', title: 'Editing' },
  raw: { file: 'site/src/content/guide/raw.md', title: 'Raw photos' },
  keywords: { file: 'site/src/content/guide/keywords.md', title: 'Keywords and captions' },
  export: { file: 'site/src/content/guide/export.md', title: 'Export' },
  hosting: { file: 'site/src/content/guide/hosting.md', title: 'Hosting' },
  glossary: { file: 'site/src/content/guide/glossary.md', title: 'Glossary' },
  faq: { file: 'site/src/content/guide/faq.md', title: 'FAQ' },
  'whats-new': { file: 'CHANGELOG.md', title: "What's new" },
};

const docs = defineCollection({
  loader: glob({
    base: '..',
    pattern: Object.values(DOCS).map((d) => d.file),
    // Name each entry by its page, not its file.
    generateId: ({ entry }) => Object.keys(DOCS).find((k) => DOCS[k].file === entry) ?? entry,
  }),
});

export const collections = { docs };
