// photoRx's version, read from web/package.json at build time (one version
// for the workspace and the page; CLAUDE.md, Releases), so the footer and
// the install page never fall behind a release.
import pkg from '../../../web/package.json';

export const VERSION: string = pkg.version;
