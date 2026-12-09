# CLAUDE.md

Operational rules for agents working on Photoraxia, whose app and binary are
**photoRx** (`photorx`), as glitcharaxia's are glitchRx. `SPEC.md` is the source of
truth for behavior (with a decision log, D-numbers), and `VOCAB.md` defines the
terms. `ROADMAP.md` holds the order of the work. `pre-brief.md` is the original brief, kept for history; where it and the
spec disagree, the spec wins.

Sister project: glitchRx at `~/coding/glitcharaxia`. Photoraxia copies its server
shell, token auth, embedded assets and design tokens (SPEC D-9). Read the
glitchRx original before re-implementing any of those, and keep behavior the same
unless the spec says otherwise. When a copied piece changes in one project, note
it in both CHANGELOGs, and keep shared practice (git, releases, hosting
docs) the same in both.

## Order of precedence

This file, then `~/.claude/design.md`, then `~/.claude/CLAUDE.md`. New features
follow `~/.claude/feature-design.md` (size it, brief, options round, slices).

## Gate

Run `just check` before calling any work done (once it exists; until then the
same commands by hand):

- `cargo fmt --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `cargo audit` (known security advisories in dependencies), when
  `cargo-audit` is installed; only vulnerabilities fail it
- `svelte-check` and `vitest` in `web/`, when `web/node_modules` exists

Report the real output. Never assume success.

## Git

Same practice as glitchRx (Phil, 2026-12-01: the two apps are a family and
develop in parallel).

- Repository since 2026-11-30, license GPL-3.0-or-later (`LICENSE`). Remote:
  `git@github.com:philcifone/photorx.git`, public (as is glitchRx). **Never push,
  tag or deploy** unless Phil asks; he usually does all three himself.
- Work on short topic branches cut from `main`, named for what they do
  (`root-flag`, `export-skip`, `hosting-docs`).
- **Merge into `main` only when Phil asks** (Phil, 2026-12-01: as in
  glitchRx); he reviews first, so `main` holds only what he has seen. Until
  then a finished branch waits, gate green, with a short summary of what is
  on it. Merge with a commit that says what the branch did:
  `git merge --no-ff BRANCH -m "Merge branch 'BRANCH': what it did"`.
- Commit as needed without asking (Phil, 2026-11-30): small, working
  commits. Conventional Commits (`feat:`, `fix:`, `docs:`, `chore:`,
  `refactor:`, `test:`, `style:`). No AI attribution lines.
- **Releases** follow glitchRx's. Versions are Semantic Versioning: before
  1.0, a new feature raises the middle number and a fix the last. One
  version for the workspace (`Cargo.toml`), `web/package.json` and the desktop app's
  `crates/photorx-desktop/tauri.conf.json`. On a
  `release-X.Y.Z` branch: move `CHANGELOG.md`'s Unreleased section under
  the new version and date, bump both versions, commit
  `chore(release): X.Y.Z`, and when Phil asks, merge into `main` as
  `Merge branch 'release-X.Y.Z': photoRx X.Y.Z`. The tag goes on that
  merge commit, `git tag -a vX.Y.Z -m "photoRx X.Y.Z"`, made by Phil unless
  he asks.
- **After the tag** (0.15.0; the same in glitchRx): pushing it runs
  `.github/workflows/release.yml`, which makes the GitHub Release (source
  and binary tarballs, `SHA256SUMS`). When it is up, `just aur X.Y.Z`
  sets `packaging/aur/PKGBUILD` to it and copies it to `~/aur/photorx`;
  there `makepkg -si` builds and installs it with pacman (Phil's desktop
  prod). Once, if a `~/.local` install exists, run `just uninstall-desktop`
  first: its launcher entry hides the package's (as in glitchRx; not every
  release, since it also turns off the Keep running service). The
  updated PKGBUILD is committed here as `chore(aur):
  X.Y.Z`. **Nothing is pushed to the AUR**: new-account registration is
  closed and Phil has no account (2026-12-07). `~/aur/photorx` is a local
  package build folder only; never suggest pushing it.
- Keep `CHANGELOG.md`'s Unreleased section current as work merges: written
  for people using photoRx, not as a commit log.
- At a release, or when a planned block of work ends, stop and summarize:
  what was built, test results, deviations from the spec, open questions,
  next step.

## Invariants (tests enforce these; SPEC section 2)

- **The library's files are never changed.** Open library files read-only. No
  code path renames, deletes or modifies anything under the library root,
  sidecars included. The only thing photoRx adds is new files in the export
  folder the user chose, which may be inside the library (SPEC D-36), never
  overwriting, except a file photoRx exported itself and that is unchanged
  since, when the user chooses Replace or Save over (D-54), and a `.phrx`
  project being edited, unchanged since it was opened (D-86); exports there
  are indexed as photos of their own. Everything
  else goes to the data folder. Tests run against a read-only fixture library.
- **No import step.** The index follows the disk; missing files are marked, not
  deleted from the index.
- **Decisions outlive paths** (fingerprint relinking, D-11).
- **The cache is disposable.** Nothing in `cache/` may be the only copy of anything.
- **Versioned formats.** Any change to the SQLite schema, `config.toml` or an
  export format bumps its version and ships a migration. Old data folders open.
- **No network calls at runtime.**

## Dev environment

- Library for development: `~/Pictures` (about 2,400 files, 37 GB: JPEG, Fujifilm
  RAF, PNG, WebP, TIFF; some darktable `.xmp` sidecars). Read-only use only.
- Data folder for development: `./data` (gitignored).
- Dev server on port 7979 (`--port 7979`, as `just serve` gives it; the app's own default is 4242, D-15), bound to 0.0.0.0 with a token (`PHOTORX_TOKEN`). glitchRx is often running
  on 7878; do not touch it. Frontend dev server on 5174.
- Check for a running photorx server before starting one. Report the port and
  the LAN URL when it starts.
- Tools on this machine: Rust 1.91, Node 22, `exiftool` and `vips` (for checking
  results by hand only; the binary must not depend on them).

## Status and the vault

- **`STATUS.md`** says where things stand: released, waiting on Phil, in
  progress, next up. Update it at the end of every block of work, before
  the summary (Phil, 2026-12-09: "I just want to know what the status is
  at all times").
- **The docs are synced two-way with Phil's Obsidian vault** by Unison
  (`~/.unison/docs-*.prf`, a systemd user timer, every minute): STATUS,
  README, CLAUDE, SPEC, VOCAB, CHANGELOG, the roadmap and `docs/`. Phil
  may edit them on his phone; his edits land here as uncommitted changes.
  Before committing, check `git status` for doc changes you did not make,
  and commit those on their own (`docs: Phil's edits from the vault`),
  never swept into other work. A file changed on both sides at once is
  skipped by the sync and reported, never merged; backups of anything it
  replaces are in `~/.local/share/unison-backups/`.

## Style

- No emojis in any file, including markdown.
- Well-commented, conventional Rust and TypeScript. A brief note where a
  technique is interesting.
- Keep `VOCAB.md` updated when a new term enters the conversation or the code,
  including Phil's words mapped to the standard ones.
- State assumptions and proceed; ask only when the answer changes the work.
  Creative calls (names, UI layout, icons, wording) are Phil's: propose, recommend
  one, wait.
- After a tangent, give a short "current status / next step" recap.

## Compatibility

photoRx is its own thing (SPEC D-12). Do not spend effort matching Lightroom,
darktable or other apps' behavior or formats. Use an open standard where one fits
cleanly; where it is ambiguous, choose our own answer and record it in the spec.

## GUI design

Decided by Phil, 2026-11-30 (SPEC D-18 to D-20):

- The glitchRx "iOS app" preset: grouped rounded cards, hairline separators,
  translucent bars, iOS switches and segmented controls. Tokens start as a copy of
  `~/coding/glitcharaxia/web/src/app.css`.
- The family top bar (`~/.claude/patterns/top-bar.md`).
- Young Serif for headings, Outfit for body, Courier Prime for mono, self-hosted.
- Gruvbox, dark and light with a toggle, green accent, **except behind photos**:
  the grid, loupe and compare use a neutral gray surround in both themes, so the
  warm background does not tint how color is judged.
- Stars are always visible, though Phil does not use them himself.
- Lucide icons at stroke 1.75; the icon table is in `VOCAB.md`. Interaction
  conventions from `~/.claude/design.md` apply as written.
- The prototype is deliberately plain: layouts beyond it go through an options
  round first (`~/.claude/feature-design.md`).
