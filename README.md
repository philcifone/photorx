# photoRx (photoraxia)

**Cull a photo library from any browser, without ever changing it.**

![A chain-link fence grown over with vines, lit trees and a house behind it, at night](docs/images/cover.webp)

<p>
  <a href="https://github.com/philcifone/photorx/tags"><img alt="Version" src="https://img.shields.io/github/v/tag/philcifone/photorx?label=version&style=flat-square&labelColor=1d2021&color=79740e"></a>
  <img alt="Status: alpha" src="https://img.shields.io/badge/status-alpha-d79921?style=flat-square&labelColor=1d2021">
  <a href="LICENSE"><img alt="License: GPL-3.0-or-later" src="https://img.shields.io/badge/license-GPL--3.0--or--later-458588?style=flat-square&labelColor=1d2021"></a>
  <img alt="Rust 1.89 or newer" src="https://img.shields.io/badge/rust-1.89%2B-a89984?style=flat-square&labelColor=1d2021&logo=rust&logoColor=d5c4a1">
  <img alt="Runs on Linux, and in the browser on any device" src="https://img.shields.io/badge/runs%20on-Linux%20%C2%B7%20any%20browser-a89984?style=flat-square&labelColor=1d2021">
</p>

**[What's new](CHANGELOG.md)** · **[Docs](site/src/content/guide/)** · **[Hosting](docs/hosting.md)** · **[glitchRx](https://github.com/philcifone/glitchrx)**

<!-- Phil: an introduction in your own words goes here, as in glitchRx's README. -->

photoRx runs on the computer that holds your photos and serves a culling
app to any browser: a computer, a tablet, or a phone on your network. It
indexes the folders of your library and follows changes on the disk, imports
from camera cards, and keeps every decision in its own data folder. Files
in the library are never moved, renamed or changed. It is the culling half of a family with
[glitchRx](https://github.com/philcifone/glitchrx), and the two run side by
side.

![photoRx on a computer: a grid of photos, flags and stars under them, five selected](docs/images/app-grid.webp)

![A photo of a red chair in the woods, with copies of the chair placed around it, and the Collage step at the right](docs/images/app-collage.webp)

<sub>The photos are my own.</sub>

## Contents

- [What it does](#what-it-does)
- [Install](#install)
- [Quick start](#quick-start)
- [Keys and gestures](#keys-and-gestures)
- [Running it on a server or for a phone](#running-it-on-a-server-or-for-a-phone)
- [Safety rules](#safety-rules)
- [Privacy](#privacy)
- [Development](#development)
- [License](#license)

## What it does

- **Browses the library as it is on disk:** a folder tree, a grid ordered
  by capture date, and a full-screen view with each photo's camera,
  exposure and file details. JPEG, PNG, WebP, AVIF, TIFF, BMP, Photoshop
  files (`.psd`, `.psb`; the flattened picture, without opening the
  layers), the previews inside Fujifilm RAF and Canon CR2 files, and
  glitchRx projects (`.glrx`), shown as their finished picture.
- **Follows the disk:** new, moved and deleted photos show up on their own.
  A moved or renamed photo keeps its decisions.
- **Libraries inside libraries:** make a folder of your main library one of its
  own, for a smaller place to work, with the same stars and edits in both.
- **Works without the drive:** if a disk is unplugged or a NAS is off, the
  library stays open to sort, and carries on once the drive is back.
- **Imports from camera cards:** finds a card when you put it in the computer
  photoRx runs on, mounts it read-only when you open it, and marks the photos
  the library already has. The rest are copied to a folder you name, by date and
  shoot, or to one for each month, and every copy is verified against the card.
- **Culling:** pick or reject, one to five stars, and a color label, by
  keyboard, by the keys under the photo, or by touch. Undo steps back one
  decision at a time.
- **Compare** two photos side by side, keeping the better one until one
  is left, and **zoom** to 100% to check focus, on both at once.
- **Select many** by dragging across them (holding and sliding on a
  phone), Shift-click or Ctrl+A, and decide on all of them at once.
- **Filter** the grid by flag, stars, color label and keyword, and
  **Find** by words (names, titles, captions, keywords, camera, lens),
  file type, camera, lens and date. **All photos** shows the whole
  library in one grid.
- **Keywords, titles, captions and notes**, one photo at a time or for a
  selection.
- **Edit** as a list of steps: exposure, white balance, levels, curves,
  HSL, vibrance, dehaze, Gray Mix, Print, Toning, Zone EQ, Detail EQ, Hue EQ, Neutrals EQ,
  a channel mixer, Collage, sharpening and more, with masks, crop, quarter
  turns, straighten and perspective. Raws (RAF, CR2, DNG) develop from the sensor data at 16
  bits, and scanRx's film frames (`.snrx`) open by their positive. Edits live in
  photoRx's data folder; the originals are never touched.
- **Dupes:** duplicate a photo to edit it another way. No file is copied: a dupe is an
  entry in photoRx with its own edit and stars, folded into its photo in the grid.
- **Text, shapes and borders:** write or draw on the photo, or put it on a
  canvas with a border, at a print's size in inches or centimeters and its dpi.
- **Looks:** 23 to start from, each a group of ordinary steps, and your own.
- **Export** the photos in view, or the ones you selected, with their
  sidecars, to a folder you choose. Nothing is ever overwritten.
- **Daily database backups,** and settings kept on the server, so they
  follow you from device to device.

## Install

It takes a few minutes and about 2 GB of memory; the result is a single
program that needs nothing else to run but libjpeg-turbo and dav1d.

### Requirements

- **Rust**, stable, 1.89 or newer: your distribution's package if it is new
  enough (Arch's is), otherwise [rustup](https://rustup.rs).
- **Node.js and npm** (a current LTS), to build the web app.
- **libjpeg-turbo** with its TurboJPEG headers.
- **dav1d**, the AV1 decoder, for AVIF photos (photoRx 0.4.0 and later).
- **git**, and optionally [just](https://github.com/casey/just), which runs
  the build steps below by name.

| System | Install |
| --- | --- |
| Arch Linux | `sudo pacman -S --needed base-devel git rust nodejs npm libjpeg-turbo dav1d just` |
| Debian, Ubuntu | `sudo apt install build-essential git pkg-config nodejs npm libturbojpeg0-dev libdav1d-dev`, then rustup from rustup.rs |
| Fedora | `sudo dnf install gcc git pkgconf nodejs npm turbojpeg-devel libdav1d-devel`, then rustup |

These are glitchRx's plus dav1d, which glitchRx will need too once it
reads AVIF (its SPEC plans it behind dav1d).

### Build

```
git clone https://github.com/philcifone/photorx.git
cd photorx
just build-all                       # the web app, then the program with it inside
```

Without `just`:

```
cd web && npm ci && npm run build && cd ..
cargo build --release
```

The program is `target/release/photorx`. The web app is built into it, so
it runs anywhere you copy it (with libjpeg-turbo and dav1d installed).

The repository also has a `PKGBUILD` (in `packaging/aur`), for those who
would rather have pacman install what they build: run `makepkg -si` there.
It is not in any package repository.

### Ready-built programs

[Each release](https://github.com/philcifone/photorx/releases) also has the
programs ready built for 64-bit PCs (`x86_64-linux.tar.gz`). They are built
on Arch and need a system as new (glibc 2.43 or later), with libjpeg-turbo
and dav1d, and webkit2gtk-4.1 for the desktop app.

### Mac

It builds from source on Apple Silicon, and is less tested there than on
Linux: [docs/macos.md](docs/macos.md).

### Update

`git pull` alone does not change the program you run: the web app is built
into it, so build again after pulling.

```
git pull && just build-all
```

A data folder made by an older version always opens in a newer one.

## Quick start

```
photorx serve --root ~/Pictures
```

Open `http://127.0.0.1:4242` in a browser. The folder tree fills in as the
library is indexed; thumbnails are made as you scroll and kept for next
time. Choose a folder, open a photo, and cull.

## Keys and gestures

| Key | In the grid (on the highlighted photo) and the photo view |
| --- | --- |
| P / X / U | Pick / reject / clear the flag |
| 1 to 5, 0 | Stars, or none |
| 6, 7, 8, 9, Shift+6 | Red, yellow, green, blue, purple label |
| Shift with a flag or star key | Move on to the next photo, once |
| Ctrl+Z | Undo the last change |
| Arrow keys | Move the highlight, or the photo |
| Space, Enter, Escape | Open the highlighted photo; back to the grid |
| I | Photo details |
| Z | Zoom to 100% and back (the photo view and compare) |
| C | Compare the photo with the next |
| Ctrl+D | Duplicate the photo, or the selected ones |
| Left / Right, Tab | In compare: keep that side; choose the side the keys act on |

On a phone, in the photo view: tap the left or right quarter of the photo
to go back or on, double tap to pick (or the action chosen in Settings),
flick down to reject, swipe sideways to move. Pinch to zoom, then drag to
look around.

## Running it on a server or for a phone

```
photorx serve --root ~/Pictures                                  # http://127.0.0.1:4242, this machine only
photorx serve --root ~/Pictures --host 0.0.0.0 --token           # from a phone over LAN or WireGuard
```

- `--host 0.0.0.0` listens on every network interface and prints a URL for
  each address.
- **Use `--token`** whenever anything but this computer can reach it: there
  are no accounts, so anyone who can reach the port can use it, and through
  it read folders in the server user's home folder and on connected drives,
  and write exports.
  `--token` adds a generated secret to the printed URL; open that URL once
  per browser and a cookie keeps you signed in. To keep the same token
  across restarts, set your own in the `PHOTORX_TOKEN` environment variable
  or a file (`--token-file FILE`); it is then printed as `?token=...` and
  stays out of logs.
- **Reach it over your own network or a VPN** such as WireGuard. Do not
  forward the port to the internet.
- **Folders:** `--root` is the library. photoRx remembers it: started
  without `--root`, it opens the library used last, or asks for one, and
  Settings can add others and switch between them. A library in a folder of
  another shares its stars and edits. With `--root`, the library is fixed for
  that run. The folder pickers reach the home
  folder of the user running the server, the library, and connected drives
  (network shares and USB disks); `hide_drives = true` in `config.toml` leaves
  the drives out.
- **Data:** the database, thumbnail cache and backups live in
  `~/.local/share/photorx`, or wherever `--data` says. Any filesystem works.
- **Very large libraries:** photoRx watches every folder for changes, and
  Linux limits how many folders one user's programs can watch in all
  (`cat /proc/sys/fs/inotify/max_user_watches`). It counts folders, not
  photos. The kernel's default scales with memory, about 80,000 on an 8 GB
  machine (8,192 on kernels older than 5.11); some distributions set
  their own (Arch: 524,288). Each watch costs the kernel up to about 1 KB
  of memory. Past the limit photoRx says so once in its log and carries
  on: changes in the folders it could not watch show up when you
  open the folder, or at the next quick index, instead of within seconds.
  The same goes for a network share changed from another computer. To raise it (on the host, for a container):

  ```
  echo fs.inotify.max_user_watches=1048576 | sudo tee /etc/sysctl.d/90-inotify.conf
  sudo sysctl --system
  ```
- **On a phone, add it to the home screen** (Safari: Share, then Add to
  Home Screen). It opens full screen with its own icon, like an app.

`docs/hosting.md` covers running it as a service on Linux, and a worked
example in a container beside glitchRx, with a photo library mounted
read-only.

## Safety rules

- **Your photos are never changed:** library files are opened read-only,
  and nothing in the library is ever renamed, moved or deleted, sidecars
  included. Decisions live in photoRx's own database.
- **The only things photoRx ever adds** are the photos you import from a card
  and new files in the export folder you choose, and **it never overwrites** anything but its own work: a
  file photoRx exported itself, or a `.phrx` project you are editing,
  when you choose Replace or Save over and the file is unchanged since.
  Anything else with the same name is kept, and you choose a new name or
  keep both. If the export folder is inside the library, the copies show
  up there as photos of their own, with their own decisions.
- **For a second guard,** mount the library read-only (and the export
  folder, if it is inside the library, as its own writable mount). At
  startup photoRx says whether the library's mount is read-only.
- **The thumbnail cache is disposable:** delete it at any time; it costs
  time, not data.

## Privacy

- photoRx makes **no outgoing network connections**, ever. `photorx serve`
  only answers the browsers that connect to it.
- Every font, script and icon of the web app is built into the program
  (Young Serif, Outfit and Courier Prime). No analytics, no tracking.
- **What goes out with an export.** JPEG, PNG, TIFF and DNG exports carry
  the camera, lens, capture date and exposure, plus your title, caption
  and keywords (never your notes); a `.phrx` project holds the original
  photo with its own metadata. **Where the photo was taken is left out of
  every one of them** unless you turn on **Include location** in the
  Export sheet, Save over included; photoRx remembers that choice on each
  device. So saving over a project or DNG with the switch off takes out a
  location it held. WebP and AVIF exports carry no metadata yet.

### The log

photoRx keeps a log of what it did and what failed, on this computer only:

- **Run as a service** (Keep running): `journalctl --user -u photorx`. The
  system decides how long it is kept.
- **The desktop app:** a text file for each day in `~/.local/state/photorx/`
  (macOS: `~/Library/Logs/photoRx/`). The last 7 are kept, and you can delete
  them at any time.

It holds file and folder names, times, errors, and the address of any device
that tried a wrong token. It never holds the token, your photos, or your
titles, captions, notes and keywords. For more detail, start it with
`PHOTORX_LOG=debug`.

## Development

```
just check        # fmt, clippy (warnings denied), all tests, then svelte-check and vitest
just web          # install web deps and build the web app into web/dist
just serve        # build everything and serve ~/Pictures on the LAN, token in ./data/token
just web-dev      # the web app with hot reload on :5174, proxying /api to photorx serve on :7979
just site-dev     # the docs and tour site with hot reload on :4341
```

Layout:

- `crates/photorx`: the server and the `photorx` command
- `web/`: the Svelte web app, embedded into the program at build time
- `docs/`: hosting, briefs, and the screenshots (`docs/images/`)
- `site/`: the docs and tour site (Astro, static; see `site/README.md`)

`SPEC.md` describes how everything behaves (its history, the decision log
and build plans, is in `docs/archive/`); `VOCAB.md` defines the terms;
`ROADMAP.md` holds the plan.

## License

GPL-3.0-or-later. See `LICENSE`.

The fonts built in, for text and for contact sheets, are their authors', under
the SIL Open Font License 1.1 or the Apache License 2.0; see the README in
`crates/photorx/fonts` and in glitchRx's `crates/glitchrx-core/fonts`.
