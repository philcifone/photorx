# Install

photoRx runs as a desktop app, or as a server that you open in a browser on
any device on your network.

## Arch Linux

The repository holds a `PKGBUILD` for Arch. It makes two packages:
`photorx`, the server, and `photorx-desktop`, the app in a window of its
own. `makepkg` fetches what it needs, builds them and has pacman install
them; you run no build steps yourself.

```sh
git clone https://github.com/philcifone/photorx.git
cd photorx/packaging/aur
makepkg -si
```

Open photoRx from your launcher, or run the server as below.

## Ready-built programs

[Each release](https://github.com/philcifone/photorx/releases) also has the
programs ready built for 64-bit PCs (`x86_64-linux.tar.gz`). They are built
on Arch and need a system as new (glibc 2.43 or later), with libjpeg-turbo
and dav1d, and webkit2gtk-4.1 for the desktop app.

## Mac

photoRx builds from source on Apple Silicon, desktop app included. It is
new there and less tested than on Linux, and there is no download yet.
[The Mac guide](https://github.com/philcifone/photorx/blob/main/docs/macos.md)
has the steps.

## Other Linux: build from source

It takes a few minutes and about 2 GB of memory. You need:

- **Rust**, 1.89 or newer: your distribution's package if it is new enough,
  otherwise [rustup](https://rustup.rs).
- **Node.js and npm** (a current LTS), to build the web app.
- **libjpeg-turbo** and **dav1d** (for AVIF photos).
- **git**, and optionally [just](https://github.com/casey/just), which
  runs the build steps by name.

| System | Install |
| --- | --- |
| Arch Linux | `sudo pacman -S --needed base-devel git rust nodejs npm libjpeg-turbo dav1d just` |
| Debian, Ubuntu | `sudo apt install build-essential git pkg-config nodejs npm libturbojpeg0-dev libdav1d-dev`, then rustup |
| Fedora | `sudo dnf install gcc git pkgconf nodejs npm turbojpeg-devel libdav1d-devel`, then rustup |

### Build the server

```sh
git clone https://github.com/philcifone/photorx.git
cd photorx
just build-all
```

Without `just`:

```sh
cd web && npm ci && npm run build && cd ..
cargo build --release
```

The program is `target/release/photorx`. The web app is built into it, so
you can copy it anywhere (with libjpeg-turbo and dav1d installed).

## Run the server

```sh
photorx serve --root ~/Pictures
```

Open `http://127.0.0.1:4242`. The folder tree fills in as the library is
scanned, and thumbnails are made as you scroll and kept for next time.

To open it from a phone or another computer, listen on the network and
add a token:

```sh
photorx serve --root ~/Pictures --host 0.0.0.0 --token
```

It prints an address for each of the machine's network addresses, with the
token on the end. Open that once in each browser; a cookie keeps you
signed in. [Hosting](/docs/hosting/) covers keeping the same token across
restarts and running photoRx as a service.

On a phone, add it to the home screen (Safari: Share, then Add to Home
Screen) and it opens full screen with its own icon, like an app.

## Update

On Arch, pull and run `makepkg -si` again. From source, build again after
pulling, as the web app is built into the program:

```sh
git pull && just build-all
```

A data folder made by an older version always opens in a newer one.

## Supported files

JPEG, PNG, WebP, AVIF, TIFF, BMP and Photoshop files (the flattened
picture); Fujifilm RAF, Canon CR2 and DNG raws, iPhone ProRAW included
(saved as "JPEG Lossless"); and glitchRx projects (`.glrx`) and photoRx's
own (`.phrx`), shown as their finished picture.
