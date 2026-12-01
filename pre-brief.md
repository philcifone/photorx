Brief: a self-hosted photo picker

One line

A browser-based culling and metadata web app tool that runs in a container. It points read-only at your photo library and keeps every rating, label, tag and note in its own store.

**Phil added**: Should be reachable over the land with token auth based access. Much like the way ~/coding/glitcharaxia works. Minus the command line tools, which would still be beneficial for batch work, potentially, I like the phone access browser, access, and desktop app idea in which I can reach it simply through the gooey on the browser if server set up and it’s broadcast on my network or if I’m on a local machine, I could do that too. I anticipate users having different workflow.



The problem

- Desktop catalogs (Lightroom, Capture One) tie your decisions to one machine and an import step, and they lock them in a proprietary database.
- Self-hosted galleries (Immich, PhotoPrism) are built for viewing and sharing, not culling.
- Phone apps can't reach a library on a ZFS pool.
- ~/coding/glitcharaxia (glitchRx) showed that a server-based editor, pointed straight at the library, removes most of that friction.

Principles

1. Originals are never written. The library is mounted read-only; that's a second guard on top of code that never writes to it.
2. No import. It indexes the folders as they are, and new files show up on their own.
3. Decisions are portable. Everything can be exported as standard XMP sidecars, which Lightroom, darktable, digiKam and Capture One read. Your work is never locked in.
4. It runs from the browser: iOS-like, works on a phone over WireGuard or the LAN, and installs as a home-screen app (PWA).
5. One small binary plus one data folder. Back it up by backing up that folder.

Core features (v1)

- Browse: the folder tree as it is on disk, a fast thumbnail grid, a full-screen loupe, and a two-up compare.
- Cull:

- 0 to 5 stars;
- pick / reject flags;
- color labels (red, yellow, green, blue, purple);
- keyboard shortcuts (P / X / U, 0-5, 6-9) and swipe gestures on a phone;
- auto-advance to the next photo.

- Metadata: keywords/tags (hierarchical, e.g. places/philly), a title, a caption and notes, all stored in the app, never in the file.
- Find: filter by rating, flag, label, tag, folder, date, camera and lens (read from EXIF), and save filters as smart collections.
- Export:

- copy or hard-link the selects to an output folder;
- write XMP sidecars into a mirror folder tree;
- export a CSV or JSON manifest;
- hand a photo straight to glitchRx.

Later

- RAW previews: show the JPEG embedded in the RAW file first; full RAW decoding later (glitchRx's RAW roadmap is shared work).
- Basic edits on the inside (crop, levels, curves, white balance), saved as recipes and never as new pixels. This is where glitchRx's recipe engine comes in.
- Duplicate and near-duplicate detection.
- Multiple users with their own ratings: share with a partner or a client and let them pick.

Architecture

- Rust server (axum) with the web GUI built into the binary.
- SQLite for all decisions. Each photo is keyed by its path and a hash of its contents, so ratings survive a rename or a move.
- Thumbnail and preview cache in the data folder; it can be rebuilt any time.
- File watching (inotify) plus a periodic rescan; read-only bind mount.
- Backups: the SQLite file plus the sidecar mirror; a ZFS snapshot of the data folder covers it.

Reused from glitchRx

- The server crate: axum, token cookie auth, folder pickers fenced to the home folder, the embedded GUI, the PWA.
- Decoders: libjpeg-turbo, TIFF, PNG, WebP; EXIF orientation; ICC profile handling.
- Preview sizing and caching.
- The iOS-style Svelte components and design tokens.
- The deployment: Arch LXC, systemd unit, env file, Cloudflare Tunnel notes.
- Later, the recipe engine for non-destructive edits, and "open in glitchRx".

The clean way to share code is to pull the common pieces (server shell, codecs, UI kit) out into crates and a component package that both apps use. That way neither project becomes a fork of the other.

Open questions

- Is it one app or two? A picker that hands off to glitchRx, or glitchRx becomes a module inside the picker? (keep separate for now. Would like an easy way to ‘send’ a pick to glitchRx (glitchRx file library?) and to keep parallel features in tandem if we update one in glitchRx, I want it updated in photoraxia. If anything, this app (photoraxia) may become its own editor in addition to culling. I don’t use many tools that Lightroom and Photoshop have and I really want the photo library feature for this, with the ability to pull an image if needed to do a couple of quick adjustments and then export like I can currently in glitch RX. So I anticipate this being a more ‘normal’ photo editor and glitchRx will remain the glitch specific app.)
- Should XMP export be on by default, or only on demand? Writing sidecars alongside the originals is impossible on a read-only mount, so it would be a mirror tree. (Only on demand, and it should be explicit to the user that this will be saved locally outside of the read-only directory and that the individual needs to copy and paste into the directory if they want these XMP files in there, or whatever you anticipate actually happening, you probably have a better vision)
- Pick/reject has no single XMP standard; Lightroom and digiKam store it differently. Pick one to follow. (Follow Lightroom I guess, that’s only one I’ve used, but I really like the pick feature. I do not star, I do use the color but starring never worked for me. I simply like being able to do a once over and pick ins. I do not even use reject personally, but you can add a reject don’t delete just reject.)
- Multi-user from day one, or later? (This is tough. I envisioned this being just like a personal use kind of like Lightroom is but you open it up on a desktop and then just use it if it’s broadcast locally I think we should use the token off at the glitch RX server uses and if we need to pipeline or add something in later in which there is a second user and they have their own directory, they want their instance pointed at can we figure that out later?)
- How big is the library? Indexing and thumbnail time for 100k+ files sets the design of the scanner. (This is also hard, I imagine people of all walks of life in different careers and sorts of photo work have different size libraries. Anticipate a library of 100,000 images but raw files normally get split up around the thousand Mark I believe or 10,000 mark depending on how the SD card splits it up and if whoever uploads it actually organizes it. )

MVP order

1. Index a read-only folder, show the thumbnail grid and the loupe.
2. Stars, flags, labels and keyboard culling, stored in SQLite.
3. Filters and smart collections.
4. Tags and captions.
5. Export the selects, plus XMP sidecars.
6. The handoff to glitchRx.

Name is Photoraxia
