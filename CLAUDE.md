# CLAUDE.md

Operational rules for agents working on Photoraxia, whose app and binary are **photoRx** (`photorx`), as glitcharaxia's are glitchRx. Where things stand: `STATUS.md`.

## The docs: one home per fact

| File | Holds | When it changes |
|---|---|---|
| `STATUS.md` | where things stand: released, waiting on Phil, in progress, next up, the release runbook | end of every block of work, kept short |
| `SPEC.md` | how photoRx behaves now | when behavior changes: edit the section, no decision log, no dates or names |
| `ROADMAP.md` | coming releases (each section is the plan it is built from), items left from shipped ones, then ideas | when plans change; a version leaves it once shipped |
| `CHANGELOG.md` | what each release changed, for people using photoRx | on the release branch, written once |
| `docs/hosting.md`, `docs/macos.md` | running it for yourself or others; building on a Mac | when hosting or the Mac build changes |
| `docs/briefs/`, `docs/options/` | a feature's brief and its options round (`~/.claude/feature-design.md`) | while the feature is designed; history after |
| `VOCAB.md` | terms, for Phil to learn from | **only when Phil asks** |
| `docs/archive/` | history: the decision log (D-1 to D-87, cited in code as "SPEC D-n") and old build plans | never; read only to look up a D-number |

Keep context small: these files are large. Search them (`grep -n`) and read the section you need, never a whole file. Don't record the same fact in two places, and don't save to memory what a doc already holds. `pre-brief.md` is the original brief, kept for history.

Order of precedence: this file, then `~/.claude/design.md`, then `~/.claude/CLAUDE.md`.

## The family

photoRx is one of a family of photo apps; the sister is **glitchRx**, at `~/coding/glitcharaxia`. They should look and feel like one family and reuse each other's features.

- photoRx copies glitchRx's server shell, token auth, embedded assets and design tokens (D-9), so glitchRx is the original for those: read it before re-implementing one, and keep the behavior the same unless `SPEC.md` says otherwise. When a copied piece changes in one app, note it in both CHANGELOGs.
- **glitchRx first:** before designing or building a feature, search glitchRx for one that exists (routes in `crates/glitchrx-serve/src/api.rs`, components in `web/src/components/`), name it to Phil and ask whether to copy it. Copy where it lives and how it is reached, not only the component.
- The editor uses `glitchrx-core` as a git dependency pinned to a glitchRx tag. `rx-develop` and `rx-raw` live here and glitchRx takes them from a photoRx tag. Each app opens only its own files (`.phrx` here, `.glrx` there); a photo reaches glitchRx as an export.
- When glitchRx needs a change, or should take something from photoRx, tell Phil plainly: "switch to glitchRx now, and do X there", with the steps (branch, what to ask that session, what to check). Open items are in `ROADMAP.md` under "To bring to glitchRx".
- Shared UI patterns live in `~/.claude/patterns/` (`top-bar.md`, `keys.md`); shared practice (git, releases, the gate, hosting docs) stays the same in both.
- glitchRx's dev server is often on 7878. Don't touch it.

## Gate

Run `just check` (or `scripts/check.sh`) before calling any work done. It prints one line per step and the full output only of a step that fails (`VERBOSE=1 just check` shows everything). Steps: `cargo fmt --check`, clippy with `-D warnings`, `cargo test`, `cargo audit` when installed (only vulnerabilities fail), `svelte-check` and `vitest` in `web/` when `web/node_modules` exists, `astro check` in `site/` when `site/node_modules` exists. Report the real result. GitHub Actions runs the same gate on every push.

## Git

- Public repository `github.com/philcifone/photorx`, GPL-3.0-or-later. **Never push, tag or deploy** unless Phil asks.
- Short topic branches cut from `main`, named for what they do. Commit small and often once the gate is green, without asking. Conventional Commits. No AI attribution lines (no `Co-Authored-By` or session links), whatever a tool's defaults say.
- Merge into `main` only when Phil asks; until then a finished branch waits, gate green, with a short summary of what is on it. `git merge --no-ff BRANCH -m "Merge branch 'BRANCH': what it did"`.
- **Releases** follow Semantic Versioning (before 1.0: a feature raises the middle number, a fix the last). On a `release-X.Y.Z` branch:
  - write the CHANGELOG section for the version, from the merges since the last release; update the README and the site where the release changes what they say;
  - bump the version in `Cargo.toml` (every crate takes it from the workspace; then `cargo update --workspace --offline` for `Cargo.lock`), `crates/photorx-desktop/tauri.conf.json`, `web/package.json` and `web/package-lock.json` (two places);
  - move the version's plan from `ROADMAP.md` to `docs/archive/build-plans.md`, keeping any open item under "Left from shipped releases";
  - commit `chore(release): X.Y.Z`; when Phil asks, merge as `Merge branch 'release-X.Y.Z': photoRx X.Y.Z` and tag that merge commit `git tag -a vX.Y.Z -m "photoRx X.Y.Z"` (Phil tags unless he asks).
  - pushing the tag runs `.github/workflows/release.yml`, which publishes the GitHub Release (source and binary tarballs, `SHA256SUMS`).
  - then `just aur X.Y.Z` (sets the PKGBUILD's version and checksum, copies it to `~/aur/photorx`, a plain local folder), and there `makepkg -si`: that pacman package is Phil's desktop prod. Commit the PKGBUILD here as `chore(aur): X.Y.Z`. **Nothing is ever pushed to the AUR** (registration is closed, Phil has no account); never suggest it. The steps are in STATUS.md's release runbook.
- At a release, or when a planned block of work ends, stop and summarize briefly: what was built, the gate result, deviations from the spec, open questions, next step.

## Invariants (tests enforce these; SPEC section 2)

- **The library's files are never changed.** Open library files read-only. No code path renames, deletes or modifies anything under the library root, sidecars included. The only thing photoRx adds is new files in the export folder the user chose, which may be inside the library, never overwriting, except a file photoRx exported itself and that is unchanged since, when the user chooses Replace or Save over, and a `.phrx` project being edited, unchanged since it was opened; exports there are indexed as photos of their own. Everything else goes to the data folder. Tests run against a read-only fixture library.
- **No import step.** The index follows the disk; missing files are marked, not deleted from the index.
- **Decisions outlive paths** (fingerprint relinking).
- **The cache is disposable.** Nothing in `cache/` may be the only copy of anything.
- **Versioned formats.** Any change to the SQLite schema, `config.toml` or an export format bumps its version and ships a migration. Old data folders open.
- **No network calls** at runtime.

A `.phrx` opens from anywhere on disk by double-click, as a `.glrx` does in glitchRx: opening is a read, so the library rules don't stand in its way.

## Dev servers

- Library for development: `~/Pictures` (about 2,400 files, 37 GB: JPEG, RAF, PNG, WebP, TIFF; some darktable `.xmp` sidecars), read-only use only. Data folder: `./data` (gitignored).
- **One server for Phil:** port 7979 (`just serve`; the app's own default is 4242), bound to 0.0.0.0 with the dev token (`PHOTORX_TOKEN`), rebuilt on `main` after a merge. Run it from a copy of the main build in the scratchpad, so building a branch in `target/` never swaps the binary under it. Check for a running one first, and give Phil the LAN URL. Frontend dev server on 5174.
- A branch server (7980 and up) only while Phil checks something, one at a time, stopped once he has seen it. Start it with the dev token (`PHOTORX_TOKEN="$(cat data/token)"`): cookies are per host, not port, so its own token would log Phil out of 7979.
- Tests that cull or change settings run on such a server against a `VACUUM INTO` copy of `data/photorx.db` in the scratchpad (symlink `cache/`), never the live database: Phil may be culling on 7979.
- Tools on this machine: Rust 1.91, Node 22, `exiftool` and `vips` (for checking results by hand only; the binary must not depend on them).

## The vault sync

The docs are synced two-way with Phil's Obsidian vault by Unison (`~/.unison/docs-*.prf`, a systemd user timer, every minute): STATUS, README, CLAUDE, SPEC, VOCAB, CHANGELOG, the roadmap and `docs/`. The vault mirrors whatever branch is checked out. His edits land here as uncommitted changes. Before committing, check `git status` for doc changes you did not make, and commit those on their own (`docs: Phil's edits from the vault`). A file changed on both sides at once is skipped by the sync, never merged; backups of anything it replaces are in `~/.local/share/unison-backups/`.

## Style

- No emojis in any file.
- Well-commented, conventional Rust and TypeScript, with a brief note where a technique is interesting.
- State assumptions and proceed; ask only when the answer materially changes the work. Creative calls (names, UI layout, icons, wording) are Phil's: propose, recommend one, wait. After a tangent, give a short "current status / next step" recap.
- photoRx is its own thing (D-12): don't spend effort matching Lightroom, darktable or other apps' behavior or formats. Use an open standard where one fits cleanly; otherwise choose our own answer and record it in `SPEC.md`.

## GUI design

- The glitchRx "iOS app" preset: grouped rounded cards, hairline separators, translucent bars, iOS switches and segmented controls. Tokens in `web/src/app.css`, from glitchRx's.
- The family top bar (`~/.claude/patterns/top-bar.md`).
- Young Serif for headings, Outfit for body, Courier Prime for mono, all self-hosted.
- Gruvbox, dark and light with a toggle, green accent, **except behind photos**: the grid, loupe and compare use a neutral gray surround in both themes, so the warm background does not tint how color is judged.
- Stars are always visible.
- Lucide icons at stroke 1.75; the icon table is in `VOCAB.md`. Interaction conventions from `~/.claude/design.md` apply as written.
- New layouts go through an options round first (`~/.claude/feature-design.md`).
