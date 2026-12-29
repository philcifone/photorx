# Hosting photoRx

photoRx is built for one person, on their own computer and their own
network. Section 1 runs it around the clock as a service on Linux; section
2 is a worked example, Phil's: an LXC container that also runs glitchRx,
with his photography dataset mounted. Both follow glitchRx's own hosting
guide, so the two services are set up the same way and sit side by side
(glitchRx on 7878, photoRx on 4242).

Sharing photoRx with other people is not covered: there are no accounts,
so anyone with the token culls your library as you. A separate server for
testers, holding nothing personal, is planned for later, as for glitchRx.

## 1. As a service on Linux

For photoRx that is always there, on a home server or in a container. The
examples use a user named `artist`; use your own.

**1. Build it** (see the README's Install), for example in `~/photorx`.

**2. Put your photos where photoRx can find them:** in your home folder, or on a
drive connected to the computer (a NAS share, a USB disk). The folder browser, for
choosing the library or the export folder from a page, shows both. photoRx does not
connect a share itself: your computer does, usually from `/etc/fstab`.

For another folder, or to leave the drives out, edit the data folder's `config.toml`
and restart photoRx:

    browse = ["/srv/photography"]
    hide_drives = true

The folder browser does not follow symlinks out of these places. Only someone who can
edit that file on the server, or the desktop app's own window, can change them; a page
with the token cannot.
For example:

    ~/media/photography     your library, mounted read-only
    ~/media/photorx         where exports go, writable

Mounting the library read-only adds a second guard on top of photoRx never
changing a photo. The export folder may be inside the library's own
dataset or disk, reached through its own writable mount. Exports then show
up in the library as photos of their own, with decisions of their own,
apart from the originals they were copied from.

**3. Make a token,** readable only by you:

```sh
mkdir -p ~/.config/photorx
printf 'PHOTORX_TOKEN=%s\n' "$(openssl rand -hex 16)" > ~/.config/photorx/env
chmod 600 ~/.config/photorx/env
```

Not on the command line (`--token=...`): every user on the machine can read
a process's arguments with `ps`.

**4. Add a systemd service,** `/etc/systemd/system/photorx.service`:

```ini
[Unit]
Description=photoRx
After=network-online.target
Wants=network-online.target

[Service]
# photoRx tells systemd when it is listening, and its version and library
# (the Status: line of systemctl status).
Type=notify
User=artist
EnvironmentFile=/home/artist/.config/photorx/env
ExecStart=/home/artist/photorx/target/release/photorx serve --host 0.0.0.0 --port 4242 --root /home/artist/media/photography
Restart=on-failure
NoNewPrivileges=yes
PrivateTmp=yes
PrivateDevices=yes
ProtectSystem=full
MemoryMax=2G

[Install]
WantedBy=multi-user.target
```

```sh
sudo systemctl daemon-reload
sudo systemctl enable --now photorx
journalctl -u photorx -n 12      # the addresses it listens on (the token stays out of the log)
```

`--root` fixes the library for the service, which suits a server with one
library. To choose it in the browser instead, leave `--root` out: the first page
asks for a folder, in the home folder of `User`, on a connected drive, or one
listed as `browse` in `config.toml`. photoRx then opens the library chosen last, and a switch restarts
it in place (systemd sees the same process). If the library's drive is late, or
goes away, the index stays open and photoRx goes on once the drive is there.

`MemoryMax` has systemd restart the service rather than let the machine run
out of memory. photoRx itself uses little; the most it needs is while it
makes thumbnails, a few photos at a time.

The log also says whether the library's mount is read-only ("both guards
on") and how many photos the first index found. photoRx answers from the
start; on a large library the folder tree fills in while the first index
runs. A very large library may hit the kernel's limit on watched folders;
photoRx then says so, and changes beyond the limit show up when their folder is
opened, or at the next quick index. Raise `fs.inotify.max_user_watches` to fix it (on the
host, for a container).

**5. Open it** at `http://SERVER-ADDRESS:4242/?token=YOUR-TOKEN` once on
each device. `cat ~/.config/photorx/env` shows the token. Then, in
Settings, choose the export folder (`~/media/photorx` above).

**Where photoRx keeps its data:** `~/.local/share/photorx`: the database
with every decision, its daily backups, and the thumbnail cache (which can
be deleted at any time). `--data DIR` puts it elsewhere. Back this folder
up with the rest of the machine.

**Updating:**

```sh
cd ~/photorx && git pull --ff-only && just build-all && sudo systemctl restart photorx
```

If a build fails, the old program keeps running until the restart, so
nothing is lost; fix the build (usually a newer Rust) and run the line
again.

**Changing the token:** write a new one into `~/.config/photorx/env` as in
step 3, restart the service, and open the new address on each device.

Reach it on the LAN or over WireGuard only: no port forwarding, no tunnel.

## 2. Phil's container, beside glitchRx

Phil's setup (2026-12-01): the Arch Linux LXC container that already runs
glitchRx (glitchRx's `docs/hosting.md`, section 8), on Proxmox. It clones
photoRx from GitHub, builds it, and runs it as a service for himself over
the LAN and WireGuard. Everything glitchRx needed is already there: the
packages, the user `phil`, the photography mount, and whichever fix for
user ids glitchRx's section 8.3 used, so the container can write to the
glitch folder.

### 2.1 Clone

The repository is public, so cloning over HTTPS needs no key, as for
glitchRx:

```sh
git clone https://github.com/philcifone/photorx.git ~/photorx
```

(A private repository would need a read-only deploy key, one per
repository, since GitHub does not let one key serve two.)

### 2.2 Mounts

On the Proxmox host. The photography dataset is already mounted read-only
for glitchRx (`mp0`), and the glitch folder inside it writable (`mp1`).
photoRx adds one writable mount for its export folder, also inside the
photography dataset:

```sh
sudo mkdir /samizdat/photography/photorx
sudo chown --reference=/samizdat/photography/glitchrx /samizdat/photography/photorx
sudo pct set ID -mp2 /samizdat/photography/photorx,mp=/home/phil/media/photorx
sudo pct reboot ID
```

The container's mounts are then:

    mp0: /samizdat/photography,mp=/home/phil/media/photography,ro=1
    mp1: /samizdat/photography/glitchrx,mp=/home/phil/media/glitch
    mp2: /samizdat/photography/photorx,mp=/home/phil/media/photorx

Proxmox makes the mount points inside the container. `chown --reference`
gives the new folder the glitch folder's owner, which the container can
already write to, whichever way its user ids are mapped.

Inside the library, photoRx sees both folders as ordinary folders,
`glitchrx/` and `photorx/`. `photorx/` fills with your exports, each a photo
of its own: culling a copy there leaves the original, and any other copy of
it, as they were. Export into a subfolder per project to keep them apart.

### 2.3 Build and run

```sh
cd ~/photorx
just build-all
mkdir -p ~/.config/photorx
printf 'PHOTORX_TOKEN=%s\n' "$(openssl rand -hex 16)" > ~/.config/photorx/env
chmod 600 ~/.config/photorx/env
```

`/etc/systemd/system/photorx.service`, section 1's with Phil's names:

```ini
[Unit]
Description=photoRx
After=network-online.target
Wants=network-online.target

[Service]
# photoRx tells systemd when it is listening, and its version and library
# (the Status: line of systemctl status).
Type=notify
User=phil
EnvironmentFile=/home/phil/.config/photorx/env
ExecStart=/home/phil/photorx/target/release/photorx serve --host 0.0.0.0 --port 4242 --root /home/phil/media/photography
Restart=on-failure
NoNewPrivileges=yes
PrivateTmp=yes
PrivateDevices=yes
ProtectSystem=full
MemoryMax=2G

[Install]
WantedBy=multi-user.target
```

```sh
sudo systemctl daemon-reload && sudo systemctl enable --now photorx
journalctl -u photorx -n 12
```

The first index of the whole photography dataset reads every folder and,
in the background, every photo's capture date; thumbnails are made as you
browse. Then open `http://CONTAINER-IP:4242/?token=...` once on each
device, and in Settings set the export folder to `~/media/photorx`.

### 2.4 Updating

```sh
cd ~/photorx && git pull --ff-only && just build-all && sudo systemctl restart photorx
```

Before updating to 0.4.0 the first time, install dav1d (AVIF decoding),
or the build stops at a missing `dav1d.pc`:

```sh
sudo pacman -S --needed dav1d
```

0.5.0 moves the database to version 4, which 0.4 cannot open. Make a
backup with the running version first, so going back stays possible:

```sh
cd ~/photorx && target/release/photorx backup
```

On its first start, 0.5.0 reads Fujifilm photos' headers again in the
background (for bursts); everything works meanwhile.

0.6.0 moves the database to version 5 (edits), which 0.5 cannot open:
back up first, as above. Its first build also fetches glitchRx's engine
(`glitchrx-core`, at its `v0.5.0` tag) from GitHub over HTTPS, so the
container needs to reach github.com while building; nothing is fetched
at runtime.

0.9.0 moves the database to version 6 (keywords, titles, captions and
notes), which 0.8 cannot open: back up first, as above. On its first
start it reads every photo's header again in the background, to read in
the keywords already in the files; everything works meanwhile.

### 2.5 Backups

- The export folder is on the photography dataset, snapshotted with it.
- The database, its daily backups and the thumbnail cache live in the
  container, in `~/.local/share/photorx`. Include the container's root in
  snapshots, as for glitchRx's settings.

Checklist:

- [ ] Cloned over HTTPS into `~/photorx`
- [ ] `photography/photorx` made and owned like `glitchrx`; `mp2` added; container rebooted
- [ ] `just build-all`
- [ ] Token file, service enabled, journal shows "both guards on"
- [ ] URL opened once per device; export folder set to `~/media/photorx` in Settings
