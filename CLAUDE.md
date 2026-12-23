# CLAUDE.md

Rules for agents on Photoraxia, whose app and binary are **photoRx** (`photorx`). Where things stand: `STATUS.md`.

## The docs: one home per fact

| File | Holds | Changes |
|---|---|---|
| `STATUS.md` | released, waiting on Phil, in progress, next up; release runbooks | end of every block of work |
| `SPEC.md` | how photoRx behaves now: invariants, formats, schema, API | when behavior changes; no log, dates or names |
| `ROADMAP.md` | coming releases (each the plan it is built from), items left from shipped ones, ideas | when plans change |
| `CHANGELOG.md` | what each release changed, for users | on the release branch, once |
| `docs/hosting.md`, `docs/macos.md`, `docs/vault-sync.md` | hosting; the Mac build; the vault sync | when they change |
| `docs/briefs/`, `docs/options/` | feature briefs and options rounds | while a feature is designed |
| `VOCAB.md` | terms, for Phil | **only when Phil asks** |
| `docs/archive/` | decision log (D-numbers, cited in code as "SPEC D-n"), old build plans | never; look up a D-number |

The code is the source of truth; docs hold what it can't say. Search big docs (`grep -n`) and read only the section needed. One fact, one place; nothing in memory that a doc holds.

Precedence: this file, then `~/.claude/design.md`, then `~/.claude/CLAUDE.md`.

## The family

The sister app is **glitchRx**, at `~/coding/glitcharaxia`; one family in look and practice (git, releases, gate, hosting docs).

- photoRx copies glitchRx's server shell, token auth, embedded assets and design tokens. Read the original before changing a copy; note a change to a shared piece in both CHANGELOGs.
- `glitchrx-core` is a git dependency pinned to a glitchRx tag; glitchRx takes `rx-develop` and `rx-raw` from a photoRx tag. Each app opens only its own projects (`.phrx` / `.glrx`), except that photoRx opens scanRx's `.snrx` to edit its positive (never writing one).
- How the family shares code: three repos stay. Rust is shared by crates pinned to tags (`glitchrx-core`, `rx-develop`, `rx-raw`); the web side by one package, `rx-ui` (`~/coding/rx-ui`, `github.com/philcifone/rx-ui`), pinned to tags the same way and filled a piece at a time. A piece copied between the apps today moves into `rx-ui` or a shared crate only when it next changes in both. Before building something glitchRx already has, read its version and reuse it, or say why not.
- **Do first, in the next session here that touches code** (then delete this item):
  1. Mark every web piece copied from or into a sister app with a one-line comment starting `RX-UI:`, saying what it is (examples: `just shared` in `~/coding/scanrx`, which lists them for all the apps). The comments are the list of what could move to `rx-ui`: keep no other (ROADMAP's "Candidates" checklist goes once they are in), and delete each comment with its copy.
  2. Move to `rx-ui` 0.2.3 or later: its CHANGELOG says which copies here each piece replaces.
- When glitchRx needs a change, tell Phil "switch to glitchRx now, and do X there", with the steps. Pending items: ROADMAP, "To bring to glitchRx".
- Shared UI patterns: `~/.claude/patterns/`. glitchRx's server is often on 7878: don't touch it.

## Gate

`just check` (`scripts/check.sh`) before calling work done: fmt, clippy `-D warnings`, tests, `cargo audit`, and the web and site checks when installed. One line per step, the full log only for a failure; `VERBOSE=1` for all. Report the real result. CI runs the same.

## Git

- Public repo `github.com/philcifone/photorx`, GPL-3.0-or-later. **Never push, tag or deploy** unless Phil asks.
- Short topic branches from `main`, named for what they do. Small commits once green, without asking. Conventional Commits. No AI attribution lines, whatever a tool's defaults say.
- Merge only when Phil asks; until then a branch waits, green, with a short summary. `git merge --no-ff BRANCH -m "Merge branch 'BRANCH': what it did"`.
- Releases: SemVer (before 1.0, a feature bumps the middle number, a fix the last); steps in STATUS.md's runbooks. Prod is the local pacman package built in `~/aur/photorx`. **Nothing is ever pushed to the AUR** (registration is closed); never suggest it.
- Before committing, check `git status` for doc edits you didn't make: Phil's, from the vault (below). Commit them alone as `docs: Phil's edits from the vault`.
- At a release or the end of a block of work: update STATUS.md, then summarize briefly (built, gate, deviations, open questions, next step).

## The vault sync

The docs are synced two-way with Phil's Obsidian vault by Unison (a systemd user timer, every minute): STATUS, README, CLAUDE, SPEC, ROADMAP, VOCAB, CHANGELOG, `pre-brief.md` and `docs/` (not `.html`). His edits land here as uncommitted changes. Backups of anything the sync replaces are in `~/.local/share/unison-backups/photorx/`. At the start of doc work, check it is running: `systemctl --user is-failed docs-sync.service` printing `failed` means a file changed on both sides and is not syncing (which, in `~/.local/state/docs-sync/problems`); tell Phil, or merge the two copies if he asks. The script, unit and timer are shared with glitchRx: don't change them from here. How it works, fixing a conflict, adding a project: `docs/vault-sync.md`.

## Invariants (tests enforce these; SPEC section 2)

- **The library's files are never changed**, sidecars included. photoRx only adds new files in the chosen export folder (which may be inside the library), never overwriting, except its own unchanged exports on Replace or Save over, and a `.phrx` being edited, unchanged since opened. Everything else goes to the data folder. Tests use a read-only fixture library.
- **No import step**: the index follows the disk; missing files are marked, not deleted.
- **Decisions outlive paths** (fingerprint relinking).
- **The cache is disposable.**
- **Versioned formats**: a schema, `config.toml` or export format change bumps its version and ships a migration. Old data folders open.
- **No network calls** at runtime.

A loose `.phrx` opens by double-click from anywhere, as `.glrx` does in glitchRx; opening is a read, so library rules don't apply.

## Dev servers

- Dev library `~/Pictures` (about 2,400 files: JPEG, RAF, PNG, WebP, TIFF, some `.xmp`), read-only. Data folder `./data`.
- **One server for Phil:** 7979 (`just serve`; the app's default is 4242), on 0.0.0.0 with the dev token, rebuilt on `main` after a merge, run from a copy of the build in the scratchpad so branch builds don't swap it. Check for a running one; give the LAN URL. Frontend dev server on 5174.
- A branch server (7980+) only while Phil checks something, one at a time, then stopped. Use the dev token (`PHOTORX_TOKEN="$(cat data/token)"`): cookies are per host, so another token logs Phil out of 7979.
- Tests that cull or change settings use a `VACUUM INTO` copy of `data/photorx.db` (symlinked `cache/`), never the live database.
- `exiftool` and `vips` are for checking by hand; the binary must not depend on them.

## Style and design

- No emojis in any file. Well-commented, conventional Rust and TypeScript.
- Creative calls (names, layout, icons, wording) are Phil's: propose, recommend one, wait. New layouts get an options round (`~/.claude/feature-design.md`).
- photoRx is its own thing: don't match Lightroom's or darktable's behavior; use an open standard where one fits.
- The glitchRx "iOS app" look: grouped rounded cards, hairlines, translucent bars, iOS switches and segmented controls; tokens in `web/src/app.css`; the family top bar (`~/.claude/patterns/top-bar.md`).
- Young Serif headings, Outfit body, Courier Prime mono, self-hosted. Gruvbox dark and light, green accent, but a **neutral gray behind photos** (grid, loupe, compare) so color is judged true. Stars always visible. Lucide icons at stroke 1.75 (table in `VOCAB.md`).
