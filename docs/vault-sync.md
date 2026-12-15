# Syncing the docs with the Obsidian vault

photoRx's docs (STATUS, README, CLAUDE, SPEC, ROADMAP, VOCAB, CHANGELOG,
`pre-brief.md` and `docs/`) are kept in two places at once: the
repository, where agents read and write them, and the Obsidian vault,
where they are read and edited on any device. Unison copies each edit to
the other side within a minute. The same setup serves glitchRx and any
project added later, all from one timer; glitchRx built it, and its
`docs/vault-sync.md` is the original of this page.

None of this lives in the repository: it is a few files in the home
folder. This page is the record of how they fit together.

## How it works

| Piece | Where | Does |
|---|---|---|
| The timer | `~/.config/systemd/user/docs-sync.timer` | starts the service a minute after boot, then every minute |
| The service | `~/.config/systemd/user/docs-sync.service` | runs the script once (`Type=oneshot`) |
| The script | `~/.local/bin/docs-sync` | runs every project's profile, each on its own, and reports problems |
| Shared settings | `~/.unison/docs-common.prf` | how every project syncs: no prompts, conflicts skipped, backups kept |
| photoRx's profile | `~/.unison/docs-photorx.prf` | the two folders and which files to sync |
| Backups | `~/.local/share/unison-backups/photorx/` | the last 10 versions of every file Unison replaced or deleted |
| Problems | `~/.local/state/docs-sync/problems` | the current conflicts, gone once they clear |

The two folders are the repository and
`<vault>/tech-docs/projects/photoraxia/claude-docs`. The shared settings
leave out code, caches and generated pages (`*.html` among them), so the
options rounds in `docs/options/` stay in the repository only.

Each run, Unison compares both folders with what they looked like at the
last run (its own records in `~/.unison/`, the `ar*` and `fp*` files):

- **Changed on one side:** copied to the other. The old version goes to
  the backups first.
- **Changed on both sides** (a *conflict*): skipped. Both versions stay
  as they are, untouched; nothing is merged and no side is picked. Every
  other file still syncs.
- **A folder that looks wholesale deleted** (a vault folder that vanished,
  a repository that moved): Unison refuses to run that project at all
  (`confirmbigdel`), rather than delete everything on the other side.

The sync follows the working tree, whatever branch is checked out: a
doc changed on a topic branch reaches the vault at once, and switching
branches syncs the other branch's copy across.

## When something needs you

A conflict, or a project Unison stopped, shows three ways:

- **A desktop notification,** "Docs sync: a file needs you", naming the
  project and the file. It comes once, not every minute, and again only
  if the set of problems changes.
- `systemctl --user status docs-sync` reads **failed**, and the journal
  says which profile said what:
  `journalctl --user -u docs-sync -n 20`.
- `cat ~/.local/state/docs-sync/problems` lists them.

Agents check the second at the start of doc work (`CLAUDE.md`, "The
vault sync").

**Fixing a conflict.** Both copies are whole files; the job is to make
them one.

```bash
# The two copies, side by side (here STATUS.md).
R=~/coding/photoraxia
V=$(grep '^root = .*claude-docs' ~/.unison/docs-photorx.prf | cut -d' ' -f3)
diff $V/STATUS.md $R/STATUS.md

# Merge them into the repository's copy (vim -d shows both).
vim -d $V/STATUS.md $R/STATUS.md

# Make the vault's copy the same: identical files are no conflict.
cp $R/STATUS.md $V/STATUS.md

# Sync now, rather than waiting a minute.
docs-sync photorx
```

An agent can do the same: ask it to merge the vault's and the repo's
copies of the file, keeping both sides' changes. Phil's edits from the
vault are committed first, on their own (`docs: Phil's edits from the
vault`), then the merge.

## Everyday commands

```bash
docs-sync                               # every project, now
docs-sync photorx                       # photoRx only
systemctl --user status docs-sync       # the last run: ok or failed
journalctl --user -u docs-sync -n 20    # what it said
systemctl --user stop docs-sync.timer   # pause syncing (start to resume)
ls ~/.local/share/unison-backups/photorx/   # replaced versions
```

## Adding a project

### With an agent

Paste this into an agent session in the new project, with its name and
the vault folder filled in:

```
Set up the vault sync for this project, as photoRx's docs/vault-sync.md
describes (~/coding/photoraxia/docs/vault-sync.md: read it first).
The vault folder is <vault>/tech-docs/projects/<project>/claude-docs.
1. Write ~/.unison/docs-<name>.prf like the existing profiles: include
   docs-common, the repository and the vault folder as the two roots, its
   own backupdir, and a path line for each doc this project has (STATUS,
   README, CLAUDE, SPEC, ROADMAP, VOCAB, CHANGELOG, docs/: only those
   that exist).
2. Create the vault folder if missing. If both sides already hold some of
   the same files and they differ, stop and show me before the first run.
3. Run `docs-sync <name>`, and check both sides match.
4. Add "The vault sync" section to this project's CLAUDE.md, as
   photoRx's has, and a docs/vault-sync.md of its own.
Nothing else changes: the script and the timer find the new profile.
```

### By hand

1. **The vault folder.** Make it in Obsidian, or
   `mkdir -p <vault>/tech-docs/projects/<project>/claude-docs`.
2. **The profile.** Copy photoRx's and change the four marked lines:

   ```bash
   cp ~/.unison/docs-photorx.prf ~/.unison/docs-NAME.prf
   vim ~/.unison/docs-NAME.prf
   ```

   ```
   # NAME's docs <-> the vault (see docs-common.prf).
   include docs-common
   # 1. The repository, then 2. the vault folder (absolute paths).
   root = /home/you/coding/PROJECT
   root = /home/you/<vault>/tech-docs/projects/PROJECT/claude-docs
   # 3. Its backups.
   backupdir = /home/you/.local/share/unison-backups/NAME
   # 4. One line per doc that exists in the project.
   path = STATUS.md
   path = README.md
   path = CLAUDE.md
   path = SPEC.md
   path = ROADMAP.md
   path = CHANGELOG.md
   path = docs
   ```

   Unison allows no comment after a value, only on a line of its own. A
   `path` that exists on neither side is harmless.
3. **The first run,** by hand, to see what it does: `docs-sync NAME`.
   With an empty vault folder it copies everything there. If both sides
   already have files that differ, they are conflicts: merge them as
   above.
4. **Done.** The timer runs the new profile from the next minute on.

**Removing a project:** delete its `~/.unison/docs-NAME.prf`. Nothing is
deleted on either side.

## Setting it up on a new machine

The setup is shared, so its full steps live in one place: glitchRx's
`docs/vault-sync.md`, "Setting it up on a new machine" (the shared
settings, the script, the unit and the timer). Then add photoRx's
profile as in [By hand](#by-hand), with these lines:

```
path = STATUS.md
path = README.md
path = CLAUDE.md
path = SPEC.md
path = ROADMAP.md
path = VOCAB.md
path = CHANGELOG.md
path = pre-brief.md
path = docs
```
