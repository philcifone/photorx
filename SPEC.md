# Photoraxia: Specification

Version 0.3 (draft), 2026-12-01 (v0.2: 2026-11-30). Written from `pre-brief.md`, Phil's answers in it,
and his review of v0.1 the same day. The app is **photoRx**; the project is
**Photoraxia** (as glitchRx / glitcharaxia).
This file is the source of truth for behavior; `VOCAB.md` defines the terms and
`CLAUDE.md` holds the rules for agents.

Status legend in the decision log: **Phil** = Phil decided (date given);
**Proposed** = Claude's recommendation, waiting for Phil's OK. Nothing marked
Proposed that is hard to undo (file formats, names, the schema) gets built past
the prototype without that OK. As of v0.2 every entry is decided.

## Decision log

| ID | Topic | Decision | Status |
|---|---|---|---|
| D-1 | Product | A self-hosted, browser-based culling and metadata tool. It reads a photo library and never writes to it; all decisions live in its own data folder. | Phil, brief |
| D-2 | Relationship to glitchRx | Separate apps. Photoraxia may grow into a "normal" light editor (crop, levels, curves, white balance); glitchRx stays the glitch app. A pick can be sent to glitchRx. | Phil, 2026-11-30 |
| D-3 | Users | Single user for v1, behind one shared token like glitchRx. A second user means a second instance (its own library and data folder) until real multi-user is designed. The schema carries an `owner_id` column from day one so multi-user later is not a migration of every row (D-14). | Phil, 2026-11-30 |
| D-4 | XMP sidecars | Only on demand, written to a mirror tree inside the data folder, never next to the originals. The UI says plainly where they went and how to copy them in (section 9). The library is mounted read-only in production, so nothing could be written there anyway. | Phil, 2026-11-30 |
| D-5 | Pick / reject | Pick is the primary culling tool; reject exists and never deletes anything. Phil does not use stars but does use color labels. Keys P / X / U (familiar from Lightroom; nothing else is borrowed from it). Stars stay visible in the UI for those who use them. | Phil, 2026-11-30 |
| D-6 | Scale target | Design for 100,000 photos, usually in folders of roughly 1,000 to 10,000 (camera and card splits). | Phil, 2026-11-30 |
| D-7 | Access | Token auth over the LAN or WireGuard, as glitchRx does it; also runs local-only with no token. Phone, desktop browser, PWA; a desktop (Tauri) wrapper later, as glitchRx has. | Phil, brief |
| D-8 | Stack | Rust (axum), SQLite (rusqlite, bundled), Svelte 5 + Vite frontend embedded in the binary. Same as glitchRx so code and habits carry over. | Phil, brief |
| D-9 | Shared code with glitchRx | **Copy now, extract later.** The prototype copies the small pieces it needs from glitchRx (token handling, embedded assets, startup banner, design tokens). Once both apps' needs are clear (after MVP step 2), the common parts move to shared crates and a shared Svelte package. Extracting first means designing an API around one user. | Phil, 2026-11-30 |
| D-10 | RAW previews | Pull "show the embedded JPEG" forward into the prototype. 886 of the 2,403 files in `~/Pictures` are Fujifilm RAF; without it a third of the grid is blank. RAF's embedded preview is a fixed header lookup (offset at byte 84), so it is cheap. Full RAW decoding stays "later". | Phil, 2026-11-30 |
| D-11 | Photo identity | A photo row is keyed by an integer id. Its **path** finds it today; its **fingerprint** (BLAKE3 of the size plus the first and last 256 KiB) finds it again after a rename or move. A full content hash is computed later, in the background, for duplicate detection. | Phil, 2026-11-30 |
| D-12 | Compatibility | **Its own thing** (Phil, 2026-11-30). No work goes into matching Lightroom, darktable or any other app's quirks. Exports use open formats (XMP, CSV, JSON) so the data is never locked in, but where a standard is ambiguous photoRx picks its own answer. | Phil, 2026-11-30 |
| D-13 | Sidecar naming | The full file name plus `.xmp` (`DSCF5390.RAF.xmp`), so a RAW and a JPEG of the same shot never share a sidecar. Written only to the mirror tree in the data folder. | Phil, 2026-11-30 |
| D-14 | Data folder | One folder holds everything: `photorx.db`, `cache/`, `xmp/`, `config.toml`. Back it up, or snapshot it, and you have everything that matters. `cache/` can be deleted at any time. | Phil, 2026-11-30 |
| D-15 | Port | **4242** (glitchRx 2323) since 0.15.0 (Phil, 2026-12-07); it was 7979 (glitchRx 7878). Development keeps 7979 and 7980, given by hand, so the installed app and a dev server never meet on one port. Frontend dev server on 5174 (glitchRx's is 5173). | Phil, 2026-11-30; 2026-12-07 |
| D-16 | Names | App and binary **photoRx** (`photorx`); project and repo **Photoraxia**. Crates `photorx-core`, `photorx-serve`, `photorx-cli`; env var `PHOTORX_TOKEN`. No software of that name found (2026-11-30); RxPhoto, a clinical photo app, is the nearest. | Phil, 2026-11-30 |
| D-17 | License | GPL-3.0-or-later, matching glitchRx, so code can move between them freely. | Phil, 2026-11-30 |
| D-18 | Style | The glitchRx "iOS app" preset with the family top bar (`~/.claude/patterns/top-bar.md`), Gruvbox chrome, green accent. | Phil, 2026-11-30 |
| D-19 | Photo surround | Neutral gray behind photos in the grid, loupe and compare, in both themes, so the warm Gruvbox background does not tint how color and exposure are judged. Gruvbox for everything else. | Phil, 2026-11-30 |
| D-20 | Icons | Lucide `flag` for pick, `flag` with a slash for reject, colored dots for labels, `star` for ratings. Table in `VOCAB.md`. | Phil, 2026-11-30 |
| D-21 | Top bar | The family top bar with the name tab, and no green action tab until Export exists. On phones inside a folder, a back arrow and the folder's own name replace the name tab. A moon/sun icon on the bar switches the theme (no "follow system" choice until there are settings). | Phil, 2026-11-30 |
| D-22 | Stacks | Decisions stay per file. A stack is worked out, not stored: a camera raw and its JPEG in the same folder with the same base name, any case (RAF+JPG). Only that pair (Phil, 2026-12-06: "It should only be like the RAW file plus the JPEG"): until then any types stacked (JPG+TIF+PSD of a scan), and now other files sharing the name stand alone. A decision on a stack is written to every file in it, in one transaction; files that disagree show as mixed until the next decision. The JPEG is the cover. Stacking is a setting (on by default), and a stack can be expanded in the grid. In the loupe, the stack's format badge opens its files side by side (a RAW and a PSD are not the same picture). Projects (`.glrx`, `.phrx`) never stack and never join a burst (Phil, 2026-12-04): a project is the editable document, and a picture exported from one takes its name, so they would always fold together and Edit would open the picture. | Phil, 2026-12-01 |
| D-23 | Settings | Behavior settings (auto-advance, backups, ...) live on the server, in SQLite per owner, so they follow you between devices. Display preferences (theme, info panel) stay per device in the browser. One settings menu holds them all. | Phil, 2026-12-01 |
| D-24 | Database backups | Automatic daily copies of the database into `<data>/backups/`, on by default, kept 14 days, a setting. The settings card says plainly that these only protect against a damaged database, not against losing the machine, and shows the folder's full path so the user can include it in their own backups. `photorx backup` makes one on demand. Off-machine backup is the user's job. | Phil, 2026-12-01 |
| D-25 | Copy photos | Copies the image files themselves (not a list) of the current filter, or of the selection once there is one, to a folder the user chooses outside the library. A dialog first says how many files go where. Existing files at the destination are never overwritten. A stack copies all its files (to confirm when built). | Phil, 2026-12-01 |
| D-26 | glitchRx projects | `.glrx` files in the library are photos to cull: grid and loupe show the project's `preview.jpg` (the edited result, 1024 px today; glitchRx may raise it). The zip is read by exact entry names with size caps, as glitchRx does. Built in 0.4.0 (`glrx.rs`): the capture date, camera and dimensions come from the original inside (its first 256 KB), and the details panel says GLRX; the preview stays 1024 px, so zoom cannot go further on a project. Later: open and export `.glrx` in photoRx, and possibly a photoRx project format glitchRx can open (a note). | Phil, 2026-12-01 |
| D-27 | Edit recipes | photoRx's future edits use glitchRx's layered recipe format, shared with it (D-9), not a second format. | Phil, 2026-12-01 |
| D-28 | Badges | On a grid cell, a dark pill below the photo holds the flag (pick: a white filled flag, so no label color can be mistaken for it; reject: a red slashed flag) and the stars; the color label is a 4 px bar along the cell's bottom edge, in the Gruvbox label colors. The current photo wears a 3 px accent ring with a white inner edge. Purple's key is Shift + 6. | Phil, 2026-12-01 |
| D-29 | Basic filter | A row stuck to the top of the grid: flag (All / Picks / Unflagged) and color labels (any of those chosen), combined. The loupe and the keyboard move through the filtered photos. A photo changed so it no longer matches stays on screen, with a red asterisk (and a red outline on its flag pill when the flag changed); the filter option it contradicts is outlined in red, and "n no longer match · Refresh" applies the filter again. The filter is in the address (`#/f/21?flag=pick&color=green,red`); opening another folder clears it. | Phil, 2026-12-01 |
| D-30 | Export | The green action tab at the top bar's right (the family pattern; an icon on phones, where the theme toggle leaves the bar for Settings) opens one Export dialog, which phase 5 extends with XMP and CSV/JSON. It copies the files in view to the **export folder** (a setting; default `<data>/exports`; any folder in the server user's home, chosen in glitchRx's folder browser, never inside the library), into a subfolder named after the source folder by default. Photos in view that no longer match the filter: the dialog asks, Include or Exclude (default Exclude). A taken name: the same size is skipped, a different file gets `name-2.ext`; nothing is overwritten. Sidecars (`name.ext.xmp` or `name.xmp`) are copied too, on by default, named to match the copy, skipped if taken. Modification times are kept. One export at a time; it runs on the server and survives closing the page. | Phil, 2026-12-01 |
| D-31 | Keys and feedback | Toggle controls (the cull bar, the filter row) are soft keys on a deck (style B of `~/.claude/patterns/keys.md`): a key goes down when pressed, by finger, mouse or keyboard, and one that is on stays half down, tinted with its color. Dark mode's deck is Gruvbox bg1, keys bg2. In the loupe, a decision that sets a mark is stamped softly on the photo (120 px, a feathered shadow at 0.18, icon at 50%, colors muted to 55%, a tiny ease in and out, 825 ms; Phil's tuning), and every move drifts the photo 4% out and the next 4% in (240 ms, eased). Moving on after a decision waits 180 ms so the stamp is seen on its photo; any press or move during the wait finishes it first. Reduced motion turns both off. The light theme's stage is `#c8c8c8`. Style C (hardware) is kept for a later theme toggle. | Phil, 2026-12-01 |
| D-32 | Undo | A key at the end of the cull bar, and Ctrl+Z (Cmd+Z) in the loupe and the grid; no gesture. Each change remembers what the photo was before; undo restores it, goes back to that photo (the loupe slides back and stamps an undo mark; the grid moves the highlight), and can repeat. Kept for one folder visit, at most 500 steps. The key is dimmed when there is nothing to undo. No redo yet. | Phil, 2026-12-01 |
| D-33 | Phone gestures | In the loupe: tap the left or right quarter for previous or next (at once), double tap the middle to pick (toggle), flick down to reject (toggle), swipe sideways to move. Double tap no longer means zoom: zoom (3.3) is pinch and Z. On touch, keys act when the finger lifts on them, not on the browser's click (which Chrome can swallow after a flick). A haptic tick waits for later. | Phil, 2026-12-01 |
| D-34 | Double tap setting; header keys | What a double tap does in the loupe is a setting (`double_tap`, stored on the server): pick, reject, 1 to 5 stars, or a color label. It toggles like its key and presses it. Default pick. The loupe header is one translucent bar (the family's frosted card color) holding X, the name and Info, with X and Info as soft keys standing on it; X (and Escape, Space, Enter) shows pressed for 160 ms before the loupe closes. | Phil, 2026-12-01 |
| D-35 | `--root` | The library flag is `--root`, as glitchRx's is, so the two services' command lines read alike; `--library` stays as another name for it. | Phil, 2026-12-01 |
| D-36 | Exports inside the library | The export folder may be inside the library (Phil, 2026-12-01: his exports belong in the photography dataset, at `photography/photorx`, mounted writable at `~/media/photorx` beside the read-only library mount). Invariant 1 becomes: the library's files are never changed; the only thing photoRx adds is new files in the chosen export folder, never overwriting. **Exports are indexed like any photo** (Phil, 2026-12-01, revising 0.1.0, which left the export folder out of the scan): each copy is a photo of its own with decisions of its own, so one photo can belong to two projects and be culled differently in each. Relinking (D-11) only looks at photos that are missing, so a copy made while its original is present never takes over the original's decisions. Any folder but the data folder's top level can be the export folder. | Phil, 2026-12-01 |
| D-37 | Big libraries | A library of any size must stay usable while it is scanned (Phil, 2026-12-01, after the first prod scan: 568,639 photos in 167,887 folders, 33 minutes, during which photoRx answered nothing, and again at every 15-minute rescan; he means to cull the 250,000-photo `iphone` folder some day, so excluding big folders is a convenience, not the fix). photoRx answers from its first second: the scan runs on its own thread and database connection, reads a batch of folders before writing them in one short transaction (milliseconds of write lock), and walks breadth first so the tree fills in from the top. Each folder is watched as the scan reads it. Changes rescan only the folders they touched. The safety-net full scan runs at 20 times the last full scan's length, from 15 minutes to a day. The folder tree is served a level at a time from an index in memory. Measured with `just bench` on a library shaped like Phil's (168k folders, 588k photos). An exclusion list (folders never scanned) follows as its own step. | Phil, 2026-12-01 |
| D-38 | Excluded folders | A list of folders left out of the library (the `excluded` setting, paths relative to it), for other apps' libraries and caches, or exports one does not want to see (Phil, 2026-12-01). Option B of the options round: a folder is excluded from its row in the folder tree (an eye-off key on hover, right click, or press and hold on a phone), after a confirmation that names its photo count; Settings lists the excluded folders, each with Include. An excluded folder is never read; its photos are marked missing, so they vanish from the tree and grid with their decisions kept, and come back as they were when it is included again. Photos in an excluded folder are never taken for the old copy of a moved photo. Excluding a folder covers its subfolders; the library itself cannot be excluded. No folders are excluded by default, and no app caches are guessed at. | Phil, 2026-12-01 |
| D-39 | All photos below | A folder's subfolder list starts with a "View all pictures in this folder" row, with the total; the top bar then reads "FOLDER · All photos" (wording Phil, 2026-12-01). It opens one grid of every photo in the folder and all folders below it, by capture date, with the usual filters, culling, loupe and export (Phil, 2026-12-01: option A of the options round, in 0.2.0). Address `#/f/ID/all`; Back returns to the folder. The loupe shows each photo's folder under its name. Built for 250,000 photos: `GET /api/folders/{id}/below` answers from a read-only connection of its own, one indexed path-range query, as newline-delimited JSON in chunks of 2,000 compact rows, gzipped; the grid shows the first chunk at once and the rest join it as they arrive (iphone in the test library: 2.4 MB, all of it in about 1 s). No schema change: sorting by capture date without an index costs about 0.1 s at that size. On the library's root it is the phase 4 "All photos". | Phil, 2026-12-01 |
| D-40 | Cull, then edit | Direction (Phil, 2026-12-01): photoRx becomes a culling app followed by a photo editor; culling is the first mode, an **edit mode** the second, inside photoRx. Edit mode starts with glitchRx's basic adjustments (its Adjust group: levels, curves, HSL, color balance, invert), copied or shared (D-9), non-destructive as recipes (D-2, D-27). Its saved form is a **`.phrx`** file, as glitchRx has `.glrx`: the recipe in glitchRx's format (D-27, so not a second recipe format) with what photoRx needs around it; its contents need a brief. glitchRx stays a separate app: photoRx reads `.glrx` (D-26) and opens a `.glrx`, or any photo, in glitchRx in one step (section 10). Culling and editing are developed separately: edit mode lives in its own modules, merges into `main` in slices, and stays hidden behind a setting until it is ready. Open for the edit-mode brief: where edits live (the data folder, since the library is never written, section 2) and where `.phrx` files are saved (the export folder, a download, or both); whether glitchRx opens `.phrx`. | Phil, 2026-12-01 |
| D-41 | Choosing the library | Option A, as glitchRx (Phil, 2026-12-01: "whatever you recommend, whatever glitchRx does"; its D-45). One library at a time, chosen in Settings (the export folder's folder browser, limited to home), or switched back to from a list of the libraries photoRx knows. `--root` pins the library for that run and Settings says so; without it photoRx opens the library chosen last, and a first start needs `--root` once. **Each library has its own database and backups** (paths are stored relative to the library, so two libraries holding `2024/IMG_0001.JPG` must never share one): the first library's are the data folder itself, as in 0.2, so nothing moves; later ones get `libraries/2`, `libraries/3`. Excluded folders stay with their library. The thumbnail cache, exports and the other settings are shared. **`config.toml` in the data folder** (version 1) holds the chosen library, the known libraries and their folders, and the settings that follow the user, which were rows in the database before; a 0.2 data folder's are copied across on its first start (the rows stay, unused). Unlike glitchRx's, it lives in the data folder, not `~/.config`, so a test server with its own `--data` never touches the real one. **A switch restarts photoRx in place:** it answers, then `exec`s `/proc/self/exe` with the same arguments (same process id, same port, the token passed along), rather than swapping the database, scanner and watcher under running requests. The page shows "Opening NAME..." and reloads at the top once the server answers with the new library. Refused while pinned or during an export. Open for later: a library whose folder moved opens as a new, empty one (its old entry remains); relinking a moved library, and a first-run picker in the browser for packaged installs. | Phil, 2026-12-01 |
| D-42 | Deleting a library | Phil, 2026-12-01, to clean up libraries added while trying things. The Library card lists every other library photoRx knows, including those whose folder is gone ("Folder not found": Delete only, no Switch), each with a red trash key. It asks first, in Phil's words: "Delete NAME? **This does not delete your images.** It deletes the database that holds all of your flags, stars, color labels and excluded folders for the images in this folder, and its backups. Are you sure you wish to delete it? This cannot be undone." Cancel and a red Delete. It removes only files photoRx named (`photorx.db` and its `-wal`, `-shm`, `-journal`, and backups named `photorx-DATE.db`), then the folder if that left it empty (never the data folder, the first library's home), then the library's entry in `config.toml`. Files first, so a failure leaves it listed to try again. Never the library in use (switch away first), never anything in the library itself; the shared thumbnail cache stays. `DELETE /api/library` with `{known}`. | Phil, 2026-12-01 |
| D-43 | Rejects, sort order, file labels (0.4.0) | The filter's flag choices are All, Picks, Rejects, Unflagged, drawn as the word All and three icons (the cull bar's Flag, filled while chosen, and FlagOff; CircleSlash for Unflagged), with the words as tooltips and labels; on a phone, Refresh and Clear sit at the end of the view toolbar so the filter stays one row. Sort order is a setting (`order`: oldest or newest; default oldest; a name order was tried and dropped before release, Phil: date only, no drop-down), set by one key in a second toolbar under the filter row that says the order and flips it (Phil moved it out of Settings: too far away), following the user; photos without a capture date go last in both date orders, and `?order=` on both photo lists carries it. File labels (`labels`: a list of file kinds; default `["glrx"]`) put a small translucent tag naming the format in the top right of the photo itself (not its square), clear of the marks below; Settings > Grid > File labels is a disclosure row opening a switch per kind. Grid size: pinch on touch screens (2 to 6 columns on a phone), a slider at the right end of the second toolbar on desktops (hover and a fine pointer), 80 to 360 px cells, double click for the usual rule; kept per device as a cell width (`photorx.cell` in browser storage), so a wider window gets more columns of the same size. The position line: a 36 px marker in the accent on a faint 2 px track along the stage's top edge (in the photo view, under the header with X and the name); in the grid it follows the scroll position, in the photo view the open photo's index among those shown; hidden when fewer than two photos are shown or the grid does not scroll. Star filter (pulled forward from 0.6.0): five star keys in the view toolbar, lit up to the one chosen, meaning at least that many stars (`stars=N` in the address); tapping the chosen one again clears it; it combines with flag and colors, and photos changed below it stay, marked, like the rest of the filter. | Phil, 2026-12-01 |
| D-44 | AVIF and Photoshop files (0.4.0) | Phil, 2026-12-01: PSD and AVIF in the library, labeled like the rest. AVIF decodes through dav1d (the `image` crate's `avif-native`), a system library as libjpeg-turbo is, and the decoder glitchRx's SPEC plans for its own AVIF reading. PSD and PSB are read by our own `psd.rs`: header and resources (ICC 1039, EXIF 1058, thumbnail 1036), the layers skipped with a seek, and the composite (RGB or gray, 8 or 16 bits, raw or PackBits) box-averaged row by row, so a 550 MB file costs about 130 MB of memory and a second. Other modes (CMYK, Lab, 32-bit, zip-compressed) fall back to the embedded 160 px thumbnail. The `psd` crate was tried and dropped: it reads the whole file and every layer. | Phil, 2026-12-01 |
| D-45 | Edit mode's ground rules | Phil, 2026-12-02. **Steps:** an edit is a list of steps run in order on the original, called steps in photoRx (glitchRx's UI says jams; photoRx is the professional-looking one). Not layers: they do not stack side by side, each works on the one before. **Tools:** glitchRx's Adjust group as it is (levels, curves, HSL, color balance, invert), plus photoRx's own: exposure, white balance, sharpening with noise reduction, straighten, perspective crop. **glitchRx is not touched while edit mode is built:** photoRx uses `glitchrx-core` as it is, pinned to a glitchRx tag (the repository is public, so any build can fetch it), and its own tools live in photoRx's code; glitchRx learns to show photoRx's steps later, in the handoff release. photoRx renders every glitchRx step (so a `.glrx` and its thumbnail look right) but offers editing only for the photo tools; glitch steps show as locked, "only editable in glitchRx". **`.phrx` and `.glrx` are one format under the hood:** the same zip with the same entries (D-27, glitchRx SPEC 8.1), told apart by the extension, the `mimetype` line (`application/vnd.photorx.project`) and the manifest's `format` (`photorx-project`), as `.docx` and `.xlsx` share one container; each app reads both, and writes its own. An edit to a library photo lives in the data folder against its fingerprint, as a Lightroom catalog holds its edits, since the library is never written and a project carries a full copy of the original. A `.phrx` is the portable form (Phil, 2026-12-02): for saving or sharing an edit, archiving and backing it up, and moving work between workspaces (the server, a desktop app) without losing a step. Open for the brief: the 8-bit pipeline (banding under strong curves), RAW files (edits apply to the embedded JPEG, not raw development), sharing one decoder so both apps decode alike, and how an edit comes back from glitchRx. | Phil, 2026-12-02 |
| D-46 | The culling toolkit (0.5.0) | Phil, 2026-12-02, from the options round. **Zoom:** Z toggles fitted and 100% at the cursor (100% is one photo pixel per screen pixel, so a phone's 3x screen shows every pixel); a pinch zooms between the fingers, Ctrl and the wheel (a trackpad pinch) at the cursor; up to twice 100%. Zoomed, a drag moves the photo (never past its edges), side taps, swipes and the flick stand down (the double tap still acts), Escape goes back to fitted first, and a chip under the header says the zoom and goes back to fitted. The full-size picture (`/api/thumb/{id}/f`) loads on the first zoom: a JPEG, a RAF's embedded JPEG and a project's preview are sent as they are, uncached; everything else is rendered at full size (quality 90, 4:4:4) into the cache. Moving to another photo goes back to fitted. In compare, both panes zoom and pan together. **Stacks:** the cover shows the formats in its top right, as the files' extensions (`JPG+RAF`). A pile of card edges behind the cover was built and dropped (Phil, 2026-12-03: the label is enough for now; the look may come back later). The label is a key: it opens the stack into its files, each a cell of its own wearing the label lit, and folds them back. The cover is the most widely readable file (JPEG, PNG, WebP, AVIF, TIFF, BMP, PSD, GLRX, then RAWs). A decision on a closed stack goes to every file in one transaction (`PATCH /api/photos`, a list of `{id, ...patch}`, all or none), and undo puts back what each file was; a stack whose files disagree shows a white outline on its label until the next decision. The filter goes by the cover. Export takes every file. Stacks are a setting (`stacks`, on), Settings > Grid. **Bursts** (rule A): the camera's own marker where there is one, otherwise shots at most 1 s apart in the same folder; a burst is drawn like a stack, labeled `×N`, and the same grouping is meant for grouping like photos later. The marker is Fujifilm's SequenceNumber (maker note tag 0x1101, read by our own few lines in `meta.rs`; schema 4 adds `photos.seq` and reads Fujifilm photos' headers again): a frame continues the burst when it is the next number within 10 s; every single press in continuous drive is frame 1, so those stay apart. Frames stamped the same second are ordered by file name, since two bursts can share a second. Bursts group the stacks' cells (a burst of RAW+JPEG shots is a burst of stacks), never two files of one shot, never across folders, and read the same in either sort order. A closed burst shows its picked frame, else its first; tapping it (or Enter) opens compare over its frames, and closing goes back to it in the grid. Its label opens and folds it, as a stack's. Keys on a closed burst in the grid change every frame (a quick reject of the whole run). Bursts are a setting (`bursts`, on), Settings > Grid. **Compare** (A, winner stays): the photo kept so far on the left, the next on the right; choosing one makes it the new left; on a phone in portrait the panes stack. Opened with C, or the Columns2 key in the photo view's header, on that photo and the next; Escape or C goes back to the photo view on the one kept. Left and Right (Up and Down) keep that side, as do the Keep keys either side of the cull bar (on a phone, a row of their own above it); the cull keys and bar act on the chosen pane (a ring; tap a pane or press Tab), and auto-advance does not apply. Each pane's caption says Kept or Next, the name, and its flag and stars. At the end, the right pane says the left one is the keeper. Losers are left as they are: rejecting them is a key away. Slices: zoom, stacks, compare, bursts. | Phil, 2026-12-02 |
| D-47 | Edit mode, Phil's answers | Phil, 2026-12-03. An Edit tab in the top bar like the Export tab (the layout through an options round); opacity on every step from the first release; masks later, brought across from glitchRx so the sister apps mask alike; names Edit and Steps and the tools' plain names; `owner = "photorx"` on photoRx's steps; straighten and perspective stored with the crop; invert offers glitchRx's seven color modes; slices start with levels, curves, HSL, color balance and invert; RAW and DNG right after the first edit release (0.7.0), as a shared crate, DNG read and exported, no conversion step. SPEC section 15. | Phil, 2026-12-03 |
| D-48 | Shared code, 16-bit and raw: the order | Phil, 2026-12-04, taking the agent's lead. **No waiting for a second copy:** glitchRx's engine already is the shared code, so what photoRx adds that glitchRx will want (exposure, white balance, sharpening and noise reduction, straighten, perspective, raw decoding, DNG) is written as a shared crate from the start: no dependency on photoRx, GPL-3.0-or-later like both apps, living in photoRx's workspace (`crates/`). Both repositories are public, so glitchRx can take it up straight from there, pinned to a photoRx tag as photoRx pins glitchRx's; it moves to a repository of its own (`git subtree split`, keeping its history) only if that gets awkward. **All of photoRx's tools go in it**, not a chosen few: it costs nothing more, and being in the library does not put a tool on glitchRx's screen; glitchRx chooses which to offer, later and in its own release. **Masks** are in glitchRx's engine already (`mask.rs`), so they are shared as they are; what photoRx brings across in 0.8.0 is the mask painting on screen. **Telling Phil when to switch** to a glitchRx session is the agent's job: when photoRx needs a glitchRx change, after each glitchRx release (photoRx moves its pin, so it can render every glitch step), and when glitchRx takes up the shared crate. Until then he stays in photoRx. glitchRx's code stays untouched during photoRx's work (D-45). **16-bit:** glitchRx's planned 0.6 (16-bit pictures, DNG export) is the one place the engine's 8-bit raster widens; photoRx does not fork it. photoRx's own tools work in floating point inside, so they gain from it at once. **Raw needs no 16-bit first:** most of a raw's extra highlight detail is recovered while developing it (exposure, white balance, highlights, in floating point, before anything is cut to 8 bits); the steps after it run at 8 bits until glitchRx's engine widens, then photoRx moves its pin and gains the rest (smoother gradients). So the order is free: photoRx 0.6.0 edit, photoRx 0.7.0 raw, and glitchRx's 16-bit release whenever Phil turns to glitchRx, best between the two or right after. | Phil, 2026-12-04 |
| D-49 | Edit and Export in the top bar | Phil, 2026-12-04, from a marked-up screenshot. A second tab does not fit a phone's top bar (the folder name is cut short already), so the green tab becomes **Edit** (on the highlighted photo in the grid, the photo shown in the photo view; greyed out with none), and **Export the photos in view** moves to the empty right end of the filter rows (where it also reads as exporting what the filter shows). In edit mode the green tab is **Export** (the edited photo), and the bar's back chevron leaves edit mode. | Phil, 2026-12-04 |
| D-50 | Edit mode is glitchRx's editor, copied | Phil, 2026-12-04: the first step UI was drawn afresh and did not match glitchRx ("steps and jams function like 1:1"). The page is now glitchRx's editor, copied from glitchRx commit ec60229 into `web/src/editor/` (step cards, levels with its histogram, curves with channel tabs, HSL color dots, sliders with number boxes, the on/off switch, list editing with drag and drop, the desktop tool rail, the phone's add tab and bottom sheet), with each cut marked `photoRx:`. The server speaks glitchRx's JSON for it (`edit/dto.rs`, copied from glitchRx 0.4.2). Cut until they come: masks (0.8.0), glitchRx's sample settings, placement and seeds (glitch tools), presets. Steps, not jams; tools by their plain names. The copies move to a package shared with glitchRx later, in a glitchRx release (D-48). | Phil, 2026-12-04 |
| D-51 | Selecting photos in the grid | Phil, 2026-12-04. On a phone, **select mode** (Phil, 2026-12-04, revised the same day; `docs/briefs/select-mode.md`, option B): a tap opens a photo in the photo view; a long press (450 ms, the photo sinking a little, a buzz where the phone has one) starts select mode with that photo selected (a light gray outline, Phil, 2026-12-04, since a green label hid the accent; a photo with a color label wears that color instead, so a color set from the bar shows at once, and after select mode only the label's own bar stays); in select mode a tap selects or deselects, and deselecting the last photo, Done or Escape ends it. A row under the top bar, the first of the filter deck, says how many are selected, with Done (Phil, 2026-12-04: the top bar, with its Edit tab, stays in view). A bar along the bottom holds View (the photo view over the selection only, from the first), Edit and Export (the selection only), and under them the photo view's cull bar, which sets flag, stars or color on every selected photo and shows a key lit only when all of them share it. While it is on, the filter rows dim and rest (Phil, 2026-12-04), so the only flag and star keys that work are the bar's, which set. On a touch device, back from the photo view or the editor (View and Edit included) the grid starts fresh: nothing selected, select mode off. Compare on the bar was held back (Phil). The bar shows over the grid only, never over the photo view or the editor; the photo view opens once its sharp picture has loaded (Phil, 2026-12-04: "it should load first"), the tapped photo sinking a little meanwhile, or after 1.2 s on a slow network, sharpening then; it opens before the address changes, so the grid never shows between. The filter rows say "N selected · Clear" for a mouse selection. Flag, star and color keys apply to every selected photo (batch culling), with no confirmation: the photos stay selected and their badges change at once, so a mistake shows, and one undo takes the whole change back. With nothing selected, Edit stays off: no editing a photo you have not chosen. Edit with several selected opens them as a filmstrip, edited one at a time, never as one batch edit. With a mouse: a click selects, Ctrl or Shift click adds, a click on the one selected photo or a double click opens it in the photo view, and the arrow keys move the selection (as in Finder). In the photo view, Edit is the green tab at the top right, as in the top bar, with the pencil-and-sparkles icon. | Phil, 2026-12-04 |
| D-52 | Tool groups | Phil, 2026-12-04, option A of two, with his word for the third. The rail and the add tab group edit mode's tools as **Light** (exposure, levels, curves), **Color** (white balance, HSL, color balance, invert), **Pixel** (sharpening, noise reduction) and **Geometry** (crop, straighten, perspective; emptied by D-59, so no longer shown). Groups are photoRx's own, set on the server's tool list, not in the copied editor's code. | Phil, 2026-12-04 |
| D-53 | Exporting an edit is glitchRx's export | Phil, 2026-12-04, option 1 of two. In edit mode the green tab is glitchRx's export, copied as it is (its sheet, the progress pill and Cancel, download, the share sheet, the save viewer, Save over, names kept on saving again). The filter row's Export stays photoRx's own: copying the original files of what the filter shows. The two stay separate; grid export is expected to be rare. | Phil, 2026-12-04 |
| D-54 | Writing over photoRx's own exports | Phil, 2026-12-04 ("the extra copies got very annoying"): glitchRx's Save over and Replace come back, limited to files photoRx exported itself and that are unchanged since (the size and modified time recorded in the `written` table, schema version 5). Never the photo, never any other file. Invariant 1 (SPEC 2.1) gains this one exception. Downloads leave no record. | Phil, 2026-12-04 |
| D-55 | photoRx's own tools: rx-develop | Phil, 2026-12-04, taking the agent's recommendations. **The shared crate is `rx-develop`** (`crates/rx-develop`): a family name, since glitchRx will depend on it too; no dependencies, plain RGB bytes in. **Tools and settings:** Exposure (`exposure`, -5 to +5 stops), White balance (`whitebalance`: `temperature` and `tint`, -100 to +100 each), Sharpen and noise (`sharpen`: `sharpen` 0 to 200 %, `radius` 0.5 to 3 px, `noise` 0 to 100). **Groups (D-52) and their icons:** Light (sun): exposure, levels, curves; Color (palette): white balance, HSL, color balance, invert; Pixel (grid): sharpen and noise; Geometry (crop): to come. **In the setlist** a photoRx step is an ordinary jam with `owner = "photorx"`; photoRx takes the setlist apart and runs each kind in its own engine, in order (15.4). Tools that reach across pixels are set in the photo's own pixels, and previews work at the photo's scale. The tools' own icons are provisional (aperture, thermometer, focus). | Phil, 2026-12-04 |
| D-56 | Geometry: straighten, perspective and crop | Phil, 2026-12-04, taking the agent's recommendations. **Straighten and Perspective are two tools** (Phil, 2026-12-04, over one tool named Transform, too close to Photoshop's), in `rx-develop`, group Geometry: `straighten` has `angle` -45 to +45 degrees (clockwise above zero, as Lightroom), `perspective` has `vertical` and `horizontal` -100 to +100 (a tilt of up to 30 degrees; above zero the top, or the right side, widens). Each is a homography (a camera rotation seen through a lens of focal length the photo's long side), read back with a Catmull-Rom filter. **The size stays:** the result is enlarged just enough to leave no empty corners (about 5 % for 2 degrees on 3:2), so the shape and pixel count are the photo's, and glitchRx's rule that steps keep the size (its D-2) holds: masks, placement and the crop still fit, and glitchRx can take the step up as it is. Rejected: geometry beside `[crop]` in the canvas, which needs a glitchRx engine release first, and which glitchRx 0.5.0 would silently ignore (its reader refuses unknown steps, not unknown tables). **Crop is glitchRx's**, already in the shared engine (`[crop]`, its D-50 and D-69), and its crop screen is copied as the editor was (D-50); photoRx always crops the result (`crop_result = true`, the Photo / Result choice hidden), so moving the frame never changes the adjustments. **Layout, first:** the step is a card with three sliders like Exposure's. Crop is glitchRx's crop button in its Canvas card at the top of the steps panel (zoom and work size cut), lit while the photo is cropped, and the crop screen takes the whole screen while open, as glitchRx's does (Phil, 2026-12-04, after first trying Crop in the Geometry menu: it sat among things that add steps, and he wanted glitchRx's consistency). The photo's full size, for its readout, comes with each preview (`X-Photo-Width`, `X-Photo-Height`). An edit holding only a crop is kept. A straighten dial on the crop screen (as in iOS Photos) may follow as a second slice. **Zoom is glitchRx's** (its SPEC 9.6, D-42; Phil, 2026-12-04): the zoom button beside crop in the Canvas card (showing the percentage while zoomed), Z, a double tap, pinch, ctrl + wheel or a trackpad pinch; 100% is one photo pixel per device pixel, up to 800%; zoomed in, a drag or the wheel pans. The preview is enlarged underneath, with a sharp patch on top: the part on screen cut from a full-resolution render, asked for 150 ms after the view holds still (`/preview` with `crop`, `max_w`, `max_h`; `X-Crop` and `X-Canvas-Width`/`-Height` place it). The server keeps the last two full-resolution renders of the photo being edited (the edit and the original), so a pan only cuts and encodes. **At fit too:** when the preview has fewer pixels than the screen shows (a tight crop of the 2048 px preview, or a large high-density screen), a patch of the whole picture from the full-resolution render takes its place 400 ms after changes stop, as glitchRx settles to an exact render. The crop screen's shapes are sized in whole pixels, so 1:1 is square to the pixel. A tap on the photo toggles full view and a hold shows the original (after 250 ms, as glitchRx; the original now comes framed by the crop, so it lines up). Later: four-corner perspective and guide lines. The step's icon is provisional (rotate-3d). | Phil, 2026-12-04 |
| D-57 | `.phrx` projects: saving | Phil, 2026-12-04 ("go ahead with the .phrx file"), following glitchRx's D-63. **The container is `.glrx`'s** (D-45), written by photoRx (`edit/phrx.rs`) rather than glitchrx-core's `Project`, whose names are glitchRx's and which carries no raw original: `mimetype` `application/vnd.photorx.project`, `project.toml` with `format = "photorx-project"`, `version = 1` (2 when the original is a CR2 or DNG, D-61), the original's entry and file name, and `writer`; `setlist.toml`; the original stored as it is (`original.jpg`, `.png`, `.tif`, or a raw, `original.raf`, `.cr2` or `.dng` (D-61): photoRx carries raw files, glitchRx does not); `preview.jpg`, the finished picture at 1024 px. Deterministic bytes (fixed timestamps and order). **The original is kept byte for byte, location included** (D-60; until 2026-12-04 the location was removed, as glitchRx does). Other photo kinds are refused with a message (save a picture). **Saving**: glitchRx's Picture or Project switch at the top of the Export sheet; a project is the export format `phrx`, so Download, Save in a folder, Keep both, Replace and Save over work for it as for a picture (D-54). **Opening** (option A, Phil, 2026-12-04: "look at the file directory and see, oh, that's a PHRX, and then open it"; glitchRx may follow): a `.phrx` in the library is a photo of kind `phrx`, culled like any, shown by its preview, with a PHRX label by default. In edit mode it starts from the project's own steps and renders on the original inside (decoded in memory, never unpacked); an edit of it is kept in the data folder like any other, an emptied one too (else it would fall back to the project's steps). The Save over card offers the project file itself when photoRx wrote it and it is unchanged since (D-54); any other `.phrx` is never written, only exported anew. A picture of a project takes the project's name. A project from a newer photoRx (a higher `version`) is refused with a message. |
| D-58 | The crop screen's geometry modes | Phil, 2026-12-04, option 1 of three (modes as in Photos), over a dial always shown and plain sliders. The crop screen gets **Crop, Straighten and Perspective** modes, a segmented control above its buttons. Crop shows the ratios as before; Straighten a ruler dial for the angle (-45 to +45, steps of 0.1 degree) and a finer grid in the frame; Perspective two dials, Vertical and Horizontal (-100 to +100). The dials set the edit's frame (D-59), never steps. Crop applies the frame and the dials as one undo step; Cancel puts both back. In Straighten and Perspective the whole moved photo shows, what the turn cuts away dimmed around the frame as in Crop (Phil, 2026-12-04), the frame held still with room around it: the page draws the edit without its frame through the matrix `POST /api/warp` works out for the frame (photo pixel to result pixel; arithmetic only), as a CSS `matrix3d`, so a dial never waits for a render. Reset clears the frame and the dials. **The ruler:** drag to slide the ticks under a fixed needle; it is caught at zero while dragging (a short vibration on Android); arrow keys step by one or ten, Home or a double tap goes to zero, the wheel slides it. **For glitchRx** (Phil: the crop tool should move there): `CropTool` stays glitchRx's, with optional hooks only (a row in place of the ratios, a row of tools, a finer grid, an area to fit, a picture to draw, a Reset hook); the modes and dials are separate components (`GeometryTool`, `Ruler`) that glitchRx takes when it has the warp (rx-develop). **Corners** (four-point perspective) are deferred (Phil, 2026-12-04); if they come, they set these same three values (no new saved fields). |
| D-59 | The frame: turn and tilts live with the crop | Phil, 2026-12-04, taking the agent's recommendations (`docs/briefs/geometry.md`): Straighten and Perspective were steps in the list while the crop was a setting of the edit, one job with two homes. Now the angle and the two tilts are the edit's **frame**, set only on the crop screen and never shown as steps. **Where:** on the finished picture, after every step and before the crop cuts it (option A), so the crop screen frames the result as a whole, as photoRx's crop already does (D-56); the tilts first, then the turn. **Saved** as a table of photoRx's own beside glitchRx's `[crop]` (option A), `[frame]` with `angle`, `vertical`, `horizontal` (a zero left out, a level frame not written), taken out before glitchRx's core reads the setlist, as photoRx's steps are; glitchRx learns the same table at the handoff (0.8.0). In memory the frame is rx-develop's two warp steps at the end of the recipe, put there on reading and taken out on writing (`edit/frame.rs`). Edits from before (dev data only; 0.6.0 had not shipped) that kept them as steps are converted on read, the first of each kind counting. The Geometry group leaves the rail, empty. | Phil, 2026-12-04 |
| D-60 | RAW and DNG: Phil's answers | Phil, 2026-12-04, the agent's recommendations in `docs/briefs/raw-and-dng.md` with two changes. **A raw is edited like any photo:** opening a RAF, CR2 or DNG in edit mode develops the raw itself (never its embedded JPEG), and every step works on it. **Raw settings** (white balance, exposure, highlights) are a `[develop]` table owned by one fixed card at the top of the step list, shown only on raws and labeled in the UI as the raw sensor's controls (layout through an options round); they work on the sensor data before it is clipped; untouched, a raw develops as shot. **The default look** is a neutral curve of photoRx's own with a highlight roll-off, judged side by side on Phil's photos before it is fixed. **Edits saved before 0.7.0** on raws switch to the developed raw too (Phil: it is a beta, nothing in prod matters yet); no `source` field. **16 bits:** photoRx's own tools run at 16 bits and a raw's setlist says `depth = 16`, following glitchRx's D-97. **DNG export:** an unedited RAF or CR2 becomes a raw DNG (mosaic kept, lossless, original not embedded); an edited photo becomes a linear DNG with the edit applied, at 16 bits. **Location is kept** in DNG exports and in `.phrx` projects (Phil: "a general photo editor ... if I'm on location somewhere, I might want the location coordinates"); glitchRx keeps its own rule. **The crate** is `rx-raw`, separate from `rx-develop`, shared with glitchRx under D-48: rawler (LGPL-2.1) for decoding, photoRx's own developing and deterministic math. | Phil, 2026-12-04 |
| D-61 | Raws and 16 bits in edit mode: how D-60 is built | The agent, 2026-12-04, following D-60. **The photo decides the depth:** an edit runs at 16 bits on a raw, on a 16-bit PNG or TIFF, and on a project holding one, at 8 on everything else; the setlist's `depth` is written from the photo when it is saved or exported, never taken from the page. Previews and thumbnails of 16-bit files other than raws start from the 8-bit preview as before; exports and the zoomed view run at the photo's depth, and TIFF and PNG exports keep 16 bits (JPEG, WebP and AVIF are 8). **A raw is decoded once** (rx-raw's slow half, a second or two) and kept in memory for the two most recent photos, so moving a slider re-develops in milliseconds; one big decode runs at a time. **The `[develop]` table** rides in the recipe in memory as a step of photoRx's own, last, which the step runner skips, as the frame does (D-58); the page sends and receives it as `develop`. A saved edit with only raw settings is kept. **A raw's size** in edit mode is its sensor's picture area (an X100V's 6240 px, not its JPEG's 4416). **DNG** is a photo kind of its own (label DNG); it is shown by the JPEG inside when that is big enough for the view, else developed as shot (a phone's DNG holds a small one). **Projects** may hold a CR2 or DNG original, written as project version 2; every other project is still version 1, so photoRx 0.6 opens it, and refuses a version 2 one with its newer-project message. | The agent, 2026-12-04 |
| D-62 | The Raw card and screen | Phil, 2026-12-04, option A of three. **The Raw card** sits left of Canvas, where glitchRx has its Encoding card, on raws only: one button (Lucide `aperture`) that names the settings ("4800 K · +0.7 EV", or "As shot") and lights when they differ from the camera's. **The Raw screen** is a bar headed "Raw sensor" under the stage, which stays the editor's own: the whole edit, steps included (Phil: a later step may lose highlights only the raw can bring back; switching steps off shows the raw alone), sharp, zoomable and held for the original as ever (Phil, 2026-12-04, after a first version showed only the preview). Five ruler dials: Temperature (2000 to 15000 K) and Tint (green -100 to magenta 100), both resting at the camera's own, Exposure (-5 to 5 EV), Highlights and Shadows (0 to 100; Shadows lifts the dark tones, highlights' mirror, Phil, 2026-12-04; since D-67 both -100 to 100, plus brighter). Done keeps them as one undo step, Cancel puts them back (dropped by D-67: leaving always keeps them), Reset is the raw as shot. **White balance** is temperature and tint (presets such as Daylight and Cloudy later); the camera's own is read back as the same through its color matrix, so the sliders start where the camera was. **The gray-point picker** (Lucide `pipette`; the loupe, Phil, 2026-12-04): armed, a round loupe appears in the middle of the picture, magnifying it with crosshairs meeting on the pixel read, a drag handle (Lucide `move`) at its foot and a check (Lucide `check`) at its top right; drag it onto something neutral grey and press the check (or Enter; arrows nudge it), and the white balance that makes that spot grey is set; the server follows the tap back through the crop and the frame to the sensor's data, averaging a small square and leaving out clipped pixels. A white balance set back to the camera's own is left out of `[develop]`, as zeros are. | Phil, 2026-12-04 |
| D-63 | DNG export: how D-60 is built | The agent, 2026-12-04, following D-60. **DNG is a picture format of its own** in the Export sheet (`dng`), written by rx-raw's `dng` module, never by glitchrx-core. **Which kind:** a photo whose edit leaves it as it is (no steps, no crop, raw settings as shot), and whose photo is a RAF or CR2 (or a project holding one), goes out as a raw DNG: rawler's converter, mosaic kept, lossless, the camera's metadata and location kept, a preview and thumbnail, the original not embedded. An untouched DNG goes out as its own bytes. Everything else is a **linear DNG**: the finished picture at 16 bits (an 8-bit photo widened), its sRGB curve undone to linear samples, the XYZ-to-sRGB matrix (D65), white balance neutral, `UniqueCameraModel` "photoRx linear sRGB" (so no reader applies a camera's profile to it), an identity `ProfileToneCurve` and `DefaultBlackRender` none (so Lightroom shows it as exported), a 1024 px preview, and the source raw's camera metadata and location when there is one. A photo with a color profile other than sRGB is converted to sRGB first (moxcms; colors outside sRGB are clipped). **photoRx reads its own linear DNGs** with no look (rx-raw's `PLAIN`), so one exported into the library looks in photoRx as it did when exported. **rawler 0.8.0's DNG reader** shifts the color pattern the wrong way from the active area, which breaks X-Trans DNGs (every DNG made from a RAF); rx-raw shifts it back, guarded by a fixture test. A linear DNG is large (about 125 MB for 26 MP: 16-bit noise does not compress). **Its name:** a DNG of a photo left as it is is a conversion, not an edit, and is offered as the photo's own name, `NAME.dng`, without `-edit` (Phil, 2026-12-04); it is not remembered as the edit's export name. **iPhone ProRAW** (checked on two iPhone 17 Pro Max files, 2026-12-04): saved as "JPEG Lossless" it opens and develops (about 1 s to decode a 48 MP file); its white balance lives in `AnalogBalance`, which rawler 0.8.0 leaves out, so rx-raw applies it to the color matrix (DNG specification). Saved as "JPEG-XL Lossless" (10 bits), rawler misreads it and panics; rx-raw refuses it with a message instead, and any panic inside rawler becomes an error. Apple's local tone map (`ProfileGainTableMap`) is not applied, so ProRAW looks a little flatter than in Photos. | The agent, 2026-12-04 |
| D-64 | Masks: how glitchRx's come across | Phil, 2026-12-05, on `docs/briefs/masks.md`. **A mask belongs to a step**, as in glitchRx: a local adjustment is a step and its mask, and a second adjustment on the same area copies the mask across (glitchRx's copy and paste of mask parts). Every one of photoRx's tools takes a mask; the raw settings and the frame and crop stay whole-picture. **Copied now** from glitchRx, marked `photoRx:` as the rest of the editor (D-50); the shared UI package comes in 0.9.0, masks included. **Order:** brush, pen and brightness range first, then gradient, radial and rectangle, all in 0.8.0. **0.8.0 is masks alone;** Open in glitchRx, the shared package and the choice of app move to 0.9.0. **On a turned or tilted photo** (Phil: "can we be lazy with any fancy perspective warps of the mask for now and fix later after usage?"): masks are kept on the photo as it is before the frame and crop, which apply last whatever was made first, so nothing depends on the order things were done in. Painting maps the screen back to the photo through the crop alone (a shift and a scale, glitchRx's code, D-52 there). While a mask is open on a photo with a turn or tilt, the stage shows the photo without them and uncropped, as the crop screen does, so every point still lands exactly; mapping through the turn and tilts comes later, only if using it asks for it. | Phil, 2026-12-05 |
| D-65 | **Each app opens its own files: no handoff** | Phil, 2026-12-05: "each file should only open in its own app"; opening one file in either app raised a question with no good answer (save a `.phrx` as a `.glrx` afterwards?). **The workflow instead:** edit in photoRx, export (a DNG, say), glitch the export in glitchRx; to update, export again from photoRx, open the new file in glitchRx and keep the jams (glitchRx's own prompt), or apply a saved setlist. **Dropped:** Open in glitchRx and back, the edit-in-which-app chooser, glitchRx reading `.phrx` and showing photoRx's steps locked (D-45), glitchRx learning `[frame]` at a handoff (D-59), opening `.glrx` for editing in photoRx (D-26's "later"), and SPEC 10's handoff. Nothing built was only for it. **Kept, each doing work of its own:** `.phrx` keeps `.glrx`'s container (D-57); `.glrx` files are culled in the grid as pictures (D-26); photoRx's steps stay marked `owner = "photorx"` in its setlists (how it tells its tools from glitchRx's on reading); the shared engine and crates (glitchrx-core, rx-raw, rx-develop). **Instead:** the two apps grow in step (D-9): shared crates and one UI package, and UI improvements carried both ways. Supersedes those parts of D-2, D-26, D-45 and D-59. | Phil, 2026-12-05 |
| D-66 | **Keywords and metadata (0.9.0)** | Phil, 2026-12-05, every recommendation of `docs/briefs/keywords.md`. (1) **Keywords already in the files are read in once** as ordinary photoRx keywords, when a photo's header is first read after schema 6 (IPTC Keywords, XMP `dc:subject` and `lr:hierarchicalSubject`, and a darktable or Lightroom sidecar beside the photo), then they are Phil's to change; a file changed later is not read for keywords again. darktable's own `darktable|...` tags are skipped, `|` becomes `/`, and a flat keyword's own `/` becomes `-` (`10/2017` reads as `10-2017`), since `/` separates levels. (2) **Edited in the loupe's info panel** (title, caption, keywords as chips with suggestions, notes) **and, for a selection, in a sheet from select mode**, keywords on only some of the selected photos shown as "on 3 of 7" (option A). (3) **A keyword list for the library** with counts, rename, merge and delete, in this release. (4) **Fields:** keywords, title, caption and notes only; correcting the capture date or a location is later, with a brief of its own. Keywords keep the case first written and match without it; a keyword no photo uses is dropped. Notes are never exported. **As built (the agent, 2026-12-05):** an edited export carries the title, caption and keywords in an XMP packet inside the file (`xmp.rs`): JPEG in an APP1 segment, PNG in an `iTXt` chunk, TIFF and DNG as tag 700, written by appending the packet and a copy of the first IFD with the tag added, so no other offset moves (a DNG already holding a packet gets only the fields it lacks). WebP, AVIF and projects carry none yet. A plain copy of an original stays byte for byte (its keywords go out with the XMP sidecars, 0.12.0 since D-67). In the panel, Enter in an empty keyword field moves to the next photo (Phil, 2026-12-05: "advance to the next one from keyword mode"). The filter's keyword is the view row's Keyword key, which opens the keyword list (the flag row has no room on a phone); a stack matches if any of its files has the keyword. Keyword changes made in the panel are not undo steps (the field's own undo works); a selection's are. | Phil, 2026-12-05 |
| D-67 | **Tone and color (0.10.0)** | Phil, 2026-12-05, on `docs/briefs/tone-and-color.md`. **Local contrast** (Phil's "clarity"): a step, edge-aware (the guided filter), with Amount, Size and a midtones control; no tick-mark dials on new steps, plain sliders (the Raw screen's dials are on hold). **Hue curves**: one step, tabs for Hue, Saturation and Brightness across the hue circle in OKLCh, the photo's colors behind the curve, colors picked on the photo, grays untouched; plus a **Neutrals** tab that tints only grays by brightness, so the tool is all in one ("I'd like that tool to kind of be all in one"); Color balance stays. **Raw sensor: Blacks and Whites and a tone curve** (option B), in floating point after the sliders, reusing the Curves editor. All in the shared crates (`rx-develop`, `rx-raw`, D-48), for glitchRx to take up in its own time. Finding things moves to 0.11.0, export and print to 0.12.0. **Later the same day (Phil):** the raw **Highlights and Shadows run -100 to 100, plus brighter and minus darker**, as Whites and Blacks ("when I go plus on highlights, they should get brighter"): rx-raw's developing **version 2**, whose Highlights is version 1's with the sign changed (minus is recovery); a version 1 table is upgraded as it is read, the picture the same. Plus Highlights and minus Shadows are new: a bump `B u^2 (1 - u)^2` at as much strength as keeps the curve from turning back; stronger would need a local method. A raw's settings the page sends without a version are the current developing's. Local contrast's full strength doubled ("a bit more extreme"). **The raw's tone curve** (slice 5): the `[develop]` table's `curve`, the Curves step's text (`IN:OUT/...`, 0 to 255, the same monotone cubic), applied per channel last in the raw's tone, on the finished sRGB values in floating point; a diagonal is left out. Part of version 2, which had not shipped. In the Raw bar, a Curve key opens the Curves editor under the dials, over the raw's histogram before the curve (the page asks for the histogram with the curve left out). **Added the same day** (Phil, on `docs/briefs/tone-eq-noise-highlights.md`): **Zone EQ** ("this is what Ansel Adams would have used"; darktable's tone equalizer, layout C), **raw noise reduction** and **rebuilt highlights**, in the Raw bar's **Detail key** (layout B), all **off unless set**; the Raw bar's dials become **plain sliders** (the tick-mark dial kept, one line to switch back). Rebuilt highlights: the `[develop]` table's `rebuild_highlights`; each clipped channel (99% of its clip point) becomes the mean of the other two times that channel's ratio to it, measured along clipped areas' edges in unclipped pixels on a 1200-px grid over the whole sensor (so preview and export agree), eased in from 90%; all three clipped goes neutral at the brightest; the tone curve's top is raised to the rebuilt grid's 99.5th percentile, at most a stop. Show clipped: `POST /api/photos/{id}/raw/clipped` (a white PNG, clipped as alpha, frame and crop applied), striped by the page. Raw noise reduction: the `[develop]` table's `noise` and `color_noise`, 0 to 100, on the white-balanced camera RGB at the size drawn, before the highlights are handled: square root (noise evened), brightness and two color differences, a five-level B3 a trous split soft-thresholded (brightness at its finest level's noise spread x 2 x setting, scaled to the coarser levels as white noise; color at each level's own spread x 4 x setting), back, and each channel's average loss (measured on up to 16 sample tiles) added back. In 256-px tiles with a 64-px margin. About 0.1 s on a preview and 0.5 s on a 26 MP export (16 threads). Lens corrections wait for beta feedback. **Zone EQ** (step `zoneeq`, group Light): a curve `zones` across 8 stops under white to white (linear Rec. 709 brightness, log2), 128 no change, up to 2 stops either way at the top and bottom, Fritsch-Carlson as the Neutrals curves; each pixel's zone is read from a **map**, its log brightness smoothed by Local contrast's guided filter (edge 0.06 of the 8 stops, about half a stop), reach 0.005 to 0.1 of the long side by **Size** 1 to 100 (default 30); the gain multiplies red, green and blue alike in linear light. A flat curve does nothing. The map key shows the map in place of the picture (`POST /api/photos/{id}/zones`, a gray PNG, frame and crop applied); the photo's zones are drawn behind the curve (the histogram's `zones`, 128 bins of the map); the pipette reads the map at the spot (`color`'s `zone`). Pickers read a step's input uncropped (`whole_input`), since photoRx crops the finished picture. **Then (Phil, the same day):** Local contrast became **Detail EQ**, a curve across the size of detail (option B; darktable's contrast equalizer), before it shipped, so with no migration; the guided filter bled into a halo at large sizes, edge-avoiding wavelets do not. Zone EQ, Detail EQ and Hue curves show under an **EQ** group in the tool list (chart-spline icon), a shelf of the page's own after Color; the server keeps their groups. Step cards lose the Settings heading, and Blend becomes a folding **Toolbox**, closed unless opened, gray or green as anything in it is set. **Vibrance, Saturation and Dehaze** (Phil, the same day, option C for each: "We should have vibrance and maybe saturation in the raw ... add a vibrance step so that other pictures can use vibrance ... Yes, add dehaze"): one engine each in rx-develop, run as a step on any photo (`vibrance`, group Color, with Vibrance and Saturation; `dehaze`, group Light) and by rx-raw in the Raw bar (the `[develop]` keys `dehaze`, `vibrance` and `saturation`, -100 to 100, part of version 2, which had not shipped), in linear light after the color matrix and before the tone curve, Dehaze first. rx-raw now depends on rx-develop (still no dependencies of its own). In the Raw bar they follow Blacks: Dehaze on its own row, Vibrance and Saturation side by side. **Then (Phil, the same day): one Raw bar, no Cancel.** The Detail key is gone: Sharpen (its own row), Noise and Color noise follow Saturation in the one grid, and Rebuild highlights and Show clipped sit under it as switches. The aperture key at the top (the Raw card's icon, lit) leaves the screen keeping the settings, as Done and Escape do; Cancel is dropped ("I figure if users are making the settings, they can just set it back to default"), so what is set there is never thrown away on the way out. Reset remains; Undo after leaving takes the visit back as one step. This replaces D-62's Cancel. **Named the Raw toolbox** (Phil, the same day: "I kind of like calling it that"): the card's heading and the bar's are "Raw toolbox" (headings carry no icon); the card's button and the closing key keep the aperture icon. **Raw Sharpen**: the `[develop]` key `sharpen`, 0 to 100 (version 2), rx-develop's Sharpen step at twice that percent and a radius of one sensor pixel, last of all on the finished picture, its radius scaled by the size drawn. **Zoomed view speed** (Phil, the same day, `docs/briefs/zoomed-speed.md`, option A: no zooming by itself): a zoomed patch renders only the part on screen at full resolution, the same pixels as the whole render there (tests compare them exactly). Each step reports its reach (rx-develop's `Reach`: a pixel, a margin, or the whole picture; glitchRx's Levels, Curves, HSL, Color balance and Invert count as a pixel when unmasked over the whole picture; a mask, Zone EQ, Dehaze and glitch steps as the whole). The steps up to the last whole-picture one run on the whole photo once and are kept (the **prefix**, one per server, keyed by the photo, those steps and the raw's settings); the later ones run on the part, grown by each margin and mapped back through the frame's straighten and perspective (`Warp::source_rect`); with no prefix, a raw develops just the part (`Sensor::render_part`, whose measurements still come from the whole sensor). A crop before the steps or a work size (glitchRx projects) renders whole as before, and a whole render already kept (a pan) is still cut from. The server marks a part render (`X-Render-Part: 1`); after one, the page asks for the next patch at once on every change rather than 150 ms after the last, and shows it even a change or two behind the soft picture. Small box means now add their neighbors directly (reach up to 8), so a part rounds exactly as the whole. On a 26 MP raw, a patch with Sharpen, Noise and Color noise went from 0.87 s to 0.06 s. **Last names before the release (Phil, the same day):** the raw's Whites and Blacks are labeled **White point** and **Black point** (the keys stay `whites` and `blacks`); **Hue curves** became **Hue EQ** (step `hueeq`, the rainbow icon kept), and its Neutrals tab a step of its own, **Neutrals EQ** (`neutralseq`, group Color, chart-spline icon for now), since it works and feels unlike the hue tabs; the two share one engine (rx-develop's `hue.rs`). None had shipped, so no migration. | Phil, 2026-12-05 |
| D-68 | **Finding things (0.11.0)** | Phil, 2026-12-06: "Write your own brief for 0.11.0. Work end to end on it": the brief (`docs/briefs/finding-things.md`) and its calls are Claude's, for Phil to try and change. **Batch culling** builds on D-51: a **sweep** (a mouse drag from one photo to another, or on a phone a long press that keeps moving) selects the run between them in the grid's order, not a rectangle, live, the grid scrolling by itself within 56 px of the top or bottom edge; a plain mouse drag replaces the selection, with Ctrl, Cmd or Shift (or in select mode) it adds; the page stops the finger's scroll only once the hold has fired, so a swipe still scrolls; the highlight moves to the sweep's end only when it ends (moved while sweeping, keeping it in view ran the grid away under the pointer). A long press in select mode now adds its photo instead of starting over. **Ctrl+A** (Cmd+A) and select mode's **Select all** select every cell shown; **Shift + an arrow** grows the selection from where it began. **All photos** heads the folder tree: the root's All photos below (D-39), labeled All photos, its back arrow to the folder list. **Find** (option C of three: a field always on screen cost a phone 50 px of grid; separate keys did not fit the row): a search key in the view row, after the keyword key, opens the **Find sheet**; `/` opens it with the cursor in its field. **Words** go to the server (`GET /api/search?q=&folder=&below=`, `find.rs`): each must be found, case aside, inside the path, title, caption, notes, any keyword, the make, model, camera name or lens; `"quoted words"` together; `-word` leaves out. Searched in Rust over the scope's rows (about 3 ms for 2,400 photos). The **lists** (file type, camera, lens, year) are counted on the page from the photo lists, which now carry each photo's camera (`find::camera_name`: make and model, the make dropped when the model starts with it) and lens; `/below` names them once each per line, as it does folders (`cameras`, `lenses`, a number per row). Each list counts what the rest of the filter lets through, its own choices left out (faceted counts). File types: RAW for every camera raw, otherwise the grid's labels. Dates: the years as chips (a year is 1 January to 31 December), and From and To; photos with no capture date drop out once a date is set. Within a list any; between parts all; a stack or burst matches if any of its files does. Search covers what is open (a folder, or All photos); a folder search that finds nothing offers "Search all photos", carrying the filter. The address keeps it all: `q`, `type` (comma list), `camera` and `lens` (repeated), `from`, `to`. The Find key shows a summary ("x100v · RAW · 2026") and is outlined when photos on screen no longer match, as the other keys. No schema change. | Claude, at Phil's request, 2026-12-06 |
| D-69 | **The site (0.12.0)** | Phil, 2026-12-06: "Just go off king. I trust you. Build yourself a brief for both 0.12.0 and 0.13.0"; CI/CD moved to 0.14.0. Brief `docs/briefs/site.md`, calls Claude's. `site/`: glitchRx's site copied (Astro, static, the hanging-tab top bar, iOS-style doc lists, the same tokens and fonts), nav Docs and Tour, the green tab Host it. **No real photos on it:** the pictures are painted by `site/scripts/demo-library.py` (numpy and Pillow, seeded: skies, ridges, water, town lights, with EXIF camera data), and the screenshots (`docs/images/`, shared with the README) are photoRx running on that library, taken by `site/scripts/screenshots.mjs` (playwright-core, a headless Chromium); `just site-shots` does it all on 127.0.0.1:7981 with its own data folder. The front page: the name over a picture, one line ("Cull, sort and develop your photo library from any device on your network"), the docs, a tour of four stops (Cull, Find, Look closely, Develop) with a screenshot each, Host it yourself. The docs are written for readers in `site/src/content/guide/` (Install, Your first cull, Keys and gestures, Finding photos, Editing, Raw photos, Keywords and captions, Export, Hosting, Glossary, FAQ); What's new is `CHANGELOG.md`. The version in the footer is read from `web/package.json`. Dev server on 4341 (glitchRx's takes 4340). No domain or deploy yet: Phil's calls; `just site-deploy` rsyncs `site/dist` to `SITE_DEST` as glitchRx's. `just check` runs `astro check` when `site/node_modules` exists. A showcase of real photos was left out: Phil's photos are never published unless he says so. | Claude, at Phil's request, 2026-12-06 |
| D-87 | **Camera info in picture exports, location by choice (0.15.2)** | Phil, 2026-12-09: if someone exports a photo, "make sure that info persists in the file itself"; then, for location, "I like having options": a switch, the agent's recommended default and wording. **Camera info:** JPEG, PNG and TIFF exports carry a fresh EXIF block (`exif_out.rs`) from what the header pass read: make, model, lens, capture date, ISO, aperture, shutter, focal length, orientation 1 (the pixels are already upright), software, and the tags the EXIF standard requires (versions, color space, pixel size, and for JPEG the component order), so `exiftool -validate` passes JPEG, PNG and DNG. Fresh, not copied: a camera's own block holds maker notes whose offsets break once rewritten. Before this, picture exports kept only the XMP of D-66. **Location, one switch for every format** (Phil: "We should be consistent with this across all formats and all apps"): the Export sheet's **Include location**, off by default and remembered per device (`exportprefs.ts`), outside the Picture and Project cards. On, the source's GPS block (read from the file at export, never kept in the index) goes into a picture's EXIF; a DNG or a project keeps the location its source has. Off, a picture gets none, and a DNG and a project's original are cleared of it in place by glitchRx's `meta::remove_location` (the picture decodes the same; a file it cannot follow is refused, never sent with its location). This **reverses D-60's "location is kept, in DNG exports and in projects"**: they now keep it only with the switch on. A DNG made from a non-raw gets the same fresh camera block as a TIFF. **Save over** repeats the last save's choice; a project or DNG photoRx never saved with the switch (opened from elsewhere, or saved before it existed) keeps what it holds, so saving over never loses a location by surprise. WebP and AVIF carry no metadata yet; the switch is shown greyed for them. glitchRx's exports carry no metadata (its D-93); the same switch is noted for it. | Phil, 2026-12-09 |
| D-86 | **Opening a `.phrx` from the desktop (0.15.2)** | Phil, 2026-12-09: "I don't like one effect working in glitchRx and not one here"; brief `docs/briefs/phrx-open.md`. A `.phrx` double-clicked in Finder or a Linux file manager (or named on `photorx-desktop`'s command line) opens photoRx in Edit, as a `.glrx` does glitchRx (its 7e0add1). **Where it is:** in the library, the library's own photo; anywhere else, a one-off session: a hidden index row whose path is absolute, under the folder row `/` (`db::LOOSE_FOLDER`), which the scan, the folder tree, All photos below and Find leave out. No schema change. The row is kept and reused; opened again after the file changed on disk, the edit made here is dropped so the file's own steps open. **Saving over it:** Phil, "I want photoRx to be able to save over its own project file." A `.phrx` opened in Edit from its own steps is recorded in `written` as it is on disk, so Save over may replace it while unchanged since, wherever it was made; this widens invariant 1 (SPEC 2.1) to projects. **How:** the desktop app's `launch_file` command (the argument on Linux, `RunEvent::Opened` on a Mac) and `POST /api/desktop/project`, from the app's own window only. Registered as `application/vnd.photorx.project` (Tauri's `fileAssociations`, `mime/app.photorx.xml`, the `.desktop` files, the AUR package). **Not yet:** a second double-click on Linux while the app runs starts a second app rather than reaching the first (glitchRx is the same; a single-instance plugin would fix both). | Phil, 2026-12-09 |
| D-85 | **Hold a setting's name to peek at its default (0.15.2)** | glitchRx D-108 (its commit ae1a352), brought across by Phil's note from glitchRx 0.9.0, 2026-12-09. Holding a setting's name (the label in a step's card) shows the photo with that setting at its default; letting go puts the value back. Not a change: the value waits in `app.defaultPeek`, outside the recipe, and neither the history nor a save sees it (`changed(false)`). A setting already at its default has nothing to show. Named `defaultPeek` in the code because EdgeTab's `peek` is something else. Same release: the effect rail's groups scroll on a short window, and a step held to start Edit mode is scrolled into view (both found in glitchRx); and a Mac `icon.icns` on Apple's grid (docs/macos.md section 3). | Phil, 2026-12-09 (a note, taken as the ask) |
| D-84 | **The data folder on a Mac** | Stays `~/.local/share/photorx` (`$XDG_DATA_HOME` when set), as on Linux, rather than moving to `~/Library/Application Support/photoRx`. photoRx's Mac app already runs that way, so nothing moves, and one set of paths serves every system (the docs, `--data`, the Keep running secrets). glitchRx decided the same for its `~/.config/glitchrx` (its D-107). | Phil, 2026-12-07 ("Whatever you think is best", in glitchRx's session) |
| D-83 | **Keep running and Open to other devices (0.15.0)** | Phil, 2026-12-07, the 0.15.0 options round (4A: "Agree with your recs"). The desktop app's server is **`photorx serve --desktop`**: on photoRx's port (4242) rather than a free one, with the token and the desktop key in the data folder (`token`, `desktop-key`, mode 600, made by whichever of app and server starts first), so a phone stays signed in from one start to the next; it listens on 127.0.0.1, or on every address when `config.toml`'s **`open_to_other_devices`** is true (a new optional key, so no config version change; `--host` still overrides). The environment variables `PHOTORX_DESKTOP` and `PHOTORX_DESKTOP_KEY` are gone. The app's own features (downloads saved by photoRx, Show in folder, folders in full, the `browse` list, and the new switches) now go by request, to the requests carrying the key, so one server serves the window and phones alike. Settings' **Other devices**, in the window only, starts with two switches. **Keep running** (Linux with a systemd user manager, default data folder, port 4242) enables the user unit `photorx.service` (`/usr/lib/systemd/user` from the package, else written to `~/.config/systemd/user` naming this `photorx`): the app's own server stops and the service takes over, serving with the window closed and from login; the window joins it when opened (it also joins any server on 4242 that answers to this folder's secrets). Off stops the service and the app serves again. **Open to other devices** (`POST /api/desktop/open`) saves the key and restarts in place; below it, this computer's addresses (no loopback, link-local or container bridges; the default route's first), a QR code of the first or the one tapped (`GET /api/desktop/qr`, SVG of `http://ADDRESS:PORT/?token=...`, made locally by the `qrcode` crate), and the token, hidden, with Copy and **New** (`POST /api/desktop/token`, confirmed in place: a new token file and a restart; the window signs itself back in). Only the window may call these three. The token cookie is now **`photorx_token_PORT`**: browsers keep cookies per host, not per port, so two photoRx servers on one computer signed each other out; the old `photorx_token` is still read. And the death signal the app asks for its server (`PR_SET_PDEATHSIG`) is set again before each in-place restart: it belongs to a thread, and was lost at a library switch, leaving the server running after the app. glitchRx takes the same (its brief, `docs/briefs/glitchrx-0.15.md`). | Phil, 2026-12-07 |
| D-82 | **The panel's width, from glitchRx (0.15.0)** | glitchRx D-103 and D-104 (Phil, 2026-12-07), taken up as D-9 asks. On a desktop the editor's panel has a resizer on its left edge (an ARIA separator): drag it, use the arrow keys (Shift for bigger steps, Home to reset), or double-click to reset; 320 to 760 px, always leaving the photo 360 px, 380 by default, kept per device (`photorx.panelWidth`). In Edit mode and the Raw toolbox the rail's column now goes to the photo, the panel keeping the width chosen (0.14.0 gave it to the panel, at 452 px). The green tab's word is in Young Serif. glitchRx's rail covered its Export tab; photoRx's does not, as its editor is a layer of its own under the top bar. | Phil, 2026-12-07, through glitchRx |
| D-81 | **Vignette and Grain on a part (0.14.0)** | The 0.14.0 brief, slice 4 (D-70 left it open). Zoomed in, an edit with Vignette or Grain now renders only the part on screen, as the pixel steps do: each needs only a pixel's place in the whole picture, which rx-develop's `Prepared::apply_part` is now told (`at`, the part's corner). Their reach is `Pixel`. The vignette still frames the crop when the crop comes after. Tests: in rx-develop and in photoRx's part renderer, a part and the same part of the whole agree exactly, with and without a crop. Lens and Retouch still render the whole photo (they move pixels). | Claude, from the brief, 2026-12-06 |
| D-80 | **While you wait (0.14.0)** | Phil, 2026-12-06, the options round (page 8, A to E, "Literally all your other recs"), and M2 for the opening ("M2 great stuff"). One set of signals for every wait, with two rules: nothing shows for the first 200 ms, and once shown a signal stays at least 400 ms (`web/src/lib/work.svelte.ts`). **A, the working line:** a short green segment gliding along the stage's top edge, under the top bar, while photoRx works on something you wait for: a preview or zoom render, the gray-point pick, an edit's download, opening a photo in the editor (it replaces the editor's own opening line), the full size on a first zoom, XMP, a list, a sheet. **B, pictures sharpen in:** when the better picture takes over 200 ms, the one shown meanwhile goes slightly soft (3 px) and the better one fades in over it: the loupe (grid thumbnail, then preview, then full size on zoom) and the editor opening (the preview while a raw develops). **C, a sheen on empty cells:** a grid thumbnail not there after 200 ms (never made) gets a slow light sweep; cached ones still fade in. **D, the desktop opens at once:** the window opens on a page bundled in the app (`crates/photorx-desktop/loading`) whose aperture (D-79) opens with the blades turning (M2) while the server starts, for at least a second, then the window goes to the server. If the server cannot start, that page says why. The token cookie is SameSite=Strict, so it is not sent on the first trip from the app's page (another site): the app loads the library a second time from the server's own page, once. **E, busy buttons:** Export's Write and Download buttons show a short moving line along their bottom edge while working. With reduced motion every signal stands still. No spinners over the photo and no guessed percentages. glitchRx takes A, B, C and E at the next handoff. | Phil, 2026-12-06 |
| D-79 | **The app icon: an aperture (0.14.0)** | Phil, 2026-12-06: options page 5, B, then "as drafted" from the early drafts (B1 of six; https://claude.ai/artifact/TxC5PSnQpGBN2xDYwZ8KBF). Lucide's aperture, the Raw toolbox's own icon, as the app icon: a Gruvbox green disc (`#b8bb26`), the hexagonal opening left the dark page color (`#1d2021`), the blade edges and rim in cream (`#ebdbb2`), on a dark full-bleed square. Two drawings: `web/public/icon.svg` (full bleed, the disc inside the 205 px circle a maskable icon keeps) and `favicon.svg` (rounded corners, the disc larger). `scripts/icons.sh` (`just icons`) makes every PNG from them: the PWA's 192, 512 and maskable 512, the 180 px home-screen icon, and the desktop app's 32, 128, 256 and 512; the website takes the favicon and home-screen icon too. Replaces the placeholder (a frame with a flag) of Phase 1. The desktop's opening animation is slice 12. | Phil, 2026-12-06 |
| D-78 | **The Lighting step (0.14.0)** | Phil, 2026-12-06, the options round (page 6) named it **Lighting** ("Tone" reads as sepia, and the name keeps its distance from other apps); "Go ahead". A new rx-develop step, `lighting` (Light group, after Exposure), for any photo, JPEG included, maskable as every step: **Highlights**, **Shadows**, **White point** and **Black point** (keys `highlights`, `shadows`, `whites`, `blacks`, as the raw settings), each -100 to 100, whole numbers. It is the raw developer's tone curve steps 4 to 7, the same code: those four functions moved from rx-raw's `curve.rs` to rx-develop's `tone.rs`, and rx-raw calls them there, so a raw looks the same whichever is used (raw output unchanged, its tests pass as before). The step runs them on the stored values (display values, after the sRGB curve), each of red, green and blue alike, through one table for the picture's depth; per pixel, so a zoomed view renders only the part on screen. Version 1. The first step written once for both apps: glitchRx takes it at the next handoff. Icon: a lightbulb (Phil, 2026-12-06). | Claude, at Phil's request, 2026-12-06 |
| D-77 | **The Raw toolbox in the step pane (0.14.0)** | Phil, 2026-12-06, the options round (options page 1: A and S2; `docs/options/2026-12-06-release-0.14.0.html`), and "Go ahead with the raw toolbox". On a desktop the Raw toolbox no longer sits under the stage (D-62's bar), shrinking the photo: it takes the step pane's place while open, as Crop takes the stage, and the photo keeps the whole stage; Done, Escape or the aperture key brings the steps back. Its settings are four cards in the steps' style: **Light** (exposure, highlights, shadows, white and black point, dehaze; the tone curve opens here), **Color** (temperature, tint, vibrance, saturation), **Detail** (sharpen, noise, color noise) and **Highlights** (rebuild highlights, show clipped). Each folds to one line of what it changed ("+0.40 EV · highlights −23", "4700 K · tint −25.4", "As shot"); which are open is remembered on the device (Light at first). The pipette, curve and close keys stay at the top; Reset and Done at the foot. The tool rail at the pane's edge steps aside while it is open. Phones are unchanged: the toolbox in the bottom sheet, one grid. | Claude, at Phil's request, 2026-12-06 |
| D-76 | **Folders the browser may open (0.14.0)** | Phil, 2026-12-06: "I can set something in config.toml, but what about the desktop instance? Can that be GUI set?", then "Yeah do all these if you recommend them" (brief slice 5, its option A, plus the desktop app). The in-page folder browser (library, export folder, Downloads folder, the editor's Save in) opens **places**: the server user's home, as before, plus the folders in `config.toml`'s **`browse`** list (`browse = ["/gamehenge/photography"]`; a new optional key, so no config version change; missing folders are skipped). A folder in another place travels in full (`/gamehenge/photography/2024`); home's stay relative, as before (a leading `/` now means a full path). The listing names its place's top (`root`) and every place (`places`), shown as a segmented control above the crumbs when there is more than one. **The desktop app** chooses every folder with the system's folder dialog (the dialog plugin's `open`, allowed by a capability added at run time for the server's own address and the main window only), which goes anywhere. It makes a second secret each launch, the **desktop key**, passed to the server in `PHOTORX_DESKTOP_KEY` and to the window's pages from that address (an initialization script, `window.__PHOTORX_DESKTOP__`); the page sends it as `X-PhotoRx-Desktop` on every request to its server. With it, the server takes a folder in full from anywhere, and `PUT /api/browse` (`{folders}`, in full; not `/`, not the data folder) changes the list at once, saved in `config.toml`. Without it (a phone, a browser, with the token alone) both are refused, so the token's reach is set by whoever runs the server. Settings in the desktop app gains **Other devices**: Home folder (always), the listed folders with Remove, and Add folder. glitchRx takes the same at the next handoff. | Claude, at Phil's request, 2026-12-06 |
| D-75 | **Contact sheet fonts (0.14.0)** | Phil, 2026-12-06, the options round (options page 4, "Your recs"; `docs/options/2026-12-06-release-0.14.0.html`). The sheet gains a **subheading** under the heading; each has a **font**: Young Serif (heading default), Outfit (subheading default), Source Serif 4, EB Garamond, Libre Baskerville, Fraunces, Work Sans, Inter, IBM Plex Sans, Courier Prime, or Helvetica (not embedded, set bold for a heading, as before). Names and page numbers move from Helvetica to Outfit. The fonts are the projects' static Regular TrueType files, unchanged, built into the binary (`crates/photorx/fonts`, about 2.2 MB, each with its OFL license; the sources in its README). Text is shaped with `rustybuzz` (kerning, ligatures), and each font goes into the PDF as a subset (`subsetter`) in a CID font (Type0, Identity-H) with a ToUnicode map; embedding a subset in a document needs no renaming under the OFL. `POST /api/sheet` takes `subheading`, `heading_font`, `subheading_font` (ids as in `sheet::Font`; defaults Young Serif and Outfit), and `GET /api/sheet/fonts/{id}.ttf` serves a font for the page's preview. The heading's room grows to 28 points (the heading is 18 points, was 13), the subheading's is 18 (10.5 points). Fonts are remembered with the layout. | Claude, at Phil's request, 2026-12-06 |
| D-74 | **Names and notices for downloads (0.14.0)** | Phil, 2026-12-06, the options round (options page 3: "Your rec for Downloads but ... a choose downloads folder setting"). Export's List and Sheet put **Save as** first under What: an outlined field, the extension following the format, starting each time as `photorx-YYYY-MM-DD` (it was the folder's name and the date); an edit's download keeps its photo's name. A taken name gets `-2`, `-3` everywhere (Save in the editor started at `-1`, as glitchRx's; Export's copies and the desktop app already used `-2`). In the **desktop app** (`PHOTORX_DESKTOP=1`), photoRx saves each download itself (`POST /api/save-download`) into the **Downloads folder** setting (`downloads_dir`, any folder in home; default the system's, `XDG_DOWNLOAD_DIR`, else `~/Downloads`), never replacing a file; a notice names the file and folder, with **Show in folder** (`POST /api/reveal`, files saved this session only: `FileManager1.ShowItems` over D-Bus, else `xdg-open` on the folder). In a browser the browser saves it and the notice says it started. A new optional setting with a default: no config version change. | Claude, at Phil's request, 2026-12-06 |
| D-73 | **Contact sheet (0.14.0)** | Phil, 2026-12-05 (ROADMAP) and 2026-12-06: "Continue with contact sheets", "Sheet is fine", "Can we do both mm/in toggle?"; brief `docs/briefs/release-0.14.0.md`, slice 3, the 0.13.0 brief's decision 6 as built. Export's What gains **Sheet**. `POST /api/sheet` takes the grid's cell ids and the layout (margin in points) and returns a download link to a PDF written by `sheet.rs`: no library, no system tools; JPEGs embedded with DCTDecode, ICC profiles once each, Helvetica (a standard font, not embedded) in WinAnsi with its width table for cutting names. The cell size is set by the page, margin, columns and rows (not by hand, which would conflict) and shown live; the page copies the server's constants (`web/src/lib/sheet.ts`). The heading starts as the folder's name and the date, each time; the rest of the layout is remembered on the device. Section 9. | Claude, at Phil's request, 2026-12-06 |
| D-72 | **The Linux desktop app (0.14.0)** | Phil, 2026-12-06: "Linux desktop tauri wrapper install first"; brief `docs/briefs/release-0.14.0.md`, slice 2. `crates/photorx-desktop` (Tauri 2, as glitchRx's D-35) runs `photorx serve` as a child process on `127.0.0.1`, a free port and a per-launch token (in the environment), rather than in-process: photoRx's restart after a library switch is an `exec` (D-41), which keeps the child's pid and port. Data folder as `photorx serve` (`--data` to change); with no library chosen, the system's folder dialog asks (`photorx library` prints the chosen one). The server stops with the app (and by `PR_SET_PDEATHSIG` if the app is killed); a server that stops on its own is reported. Downloads go to the Downloads folder under a free name. Installed per user by `scripts/install-desktop.sh` (`just install-desktop`). No bundles yet. | Claude, at Phil's request, 2026-12-06 |
| D-71 | **Sidecars and lists (0.14.0)** | Phil, 2026-12-06: "work on 0.14.0. Stop after each slice"; brief `docs/briefs/release-0.14.0.md`, slice 1, the 0.13.0 brief's decision 5 as built. Export's sheet gains **What** (Photos, XMP, List; remembered on the device). **XMP** writes the photos' sidecars into `<data>/xmp/` (`POST /api/sidecars`): `xmp:Rating`, `xmp:Label`, `photorx:Flag`, title, caption and keywords as an export carries them (D-66), `photorx:Version` 1, in photoRx's namespace `https://github.com/philcifone/photorx/xmp/1.0/`; notes left out (D-66 over the first table in section 9). Only photos with something to say get one; ours in `<data>/xmp/` is removed when its photo has nothing now; each is written whole and renamed into place. The sheet gives `rsync -av --ignore-existing <data>/xmp/ <library>/` and says that a sidecar copied once is not updated by it. **List** downloads CSV or JSON (`POST /api/list`, through the download links), version 1 as section 9. Names for Phil's veto. No schema change. | Claude, at Phil's request, 2026-12-06 |
| D-70 | **Corrections (0.13.0)** | Phil, 2026-12-06: "Build yourself a brief for both 0.12.0 and 0.13.0, then follow them end to end"; brief `docs/briefs/export-and-corrections.md`, calls Claude's. Four new rx-develop steps, so glitchRx can take them up: **Vignette** (`vignette`, Light): amount -100 (darker corners) to 100 (lighter), midpoint, roundness, feather; a superellipse from the kept picture's centre (it follows the crop, which comes after the steps), worked in linear light. **Grain** (`grain`, Pixel): amount, size, roughness; seeded value noise in the photo's own pixels (the same grain at any size, so preview and export agree), monochrome, strongest in the midtones. **Lens** (`lens`, Pixel): distortion, vignetting and **Red / cyan fringe** and **Blue / yellow fringe** (keys `red_cyan`, `blue_yellow`; Phil, 2026-12-06: the seam each closes, labels from the page's `labels.ts`) by hand, plus the choice `camera` (on by default): the correction the camera maker stored in the file, read by photoRx with no database and no network: a Fujifilm RAF's GeometricDistortion, ChromaticAberration and Vignetting params (nine knots across the half-diagonal, read as darktable reads them) or a DNG's OpcodeList3 WarpRectilinear and FixVignetteRadial. The server reads it once per file and puts it into the step as a hidden text setting `profile`, so a saved edit renders the same wherever it goes. Each color plane is resampled at its own radius (Catmull-Rom), enlarged just enough to keep the frame filled. A new Lens step goes to the top of the list. CR2 and lensfun stay out. **Retouch** (`retouch`, Pixel): spots kept as the text setting `spots` (`h|c x y r sx sy; ...`: Heal or Clone, the centre as shares of the photo, the radius as a share of the long edge, the source's centre), run in order. Heal is seamless cloning solved in closed form: the source plus the harmonic correction (the Poisson integral over the circle) that meets the surroundings at the edge. A tap places a spot with the last size and the server picks a source (`POST /api/photos/{id}/spot-source`: rings around the spot, the best match of surroundings, avoiding busy sources); a drag draws a bigger one; circles and their edges drag. While spots are placed, a turned or tilted frame is left off the stage, as for masks. New tool kinds in rx-develop: a tool may have **choices** (shown as a segmented control) and **text settings** (`TextInfo`). **Guided upright** on the crop screen's Perspective mode: **Draw lines** along edges (steep counts as vertical); from two lines on, `POST /api/upright` finds the turn and both tilts that make them straight (Nelder-Mead over the frame's own matrix, rx-develop's `upright`), and the dials take the values; the lines are kept in the photo's pixels, follow the frame, and are not saved. CropTool gains an optional overlay hook. Vignette, Grain, Lens and Retouch need the whole picture, so a zoomed view of an edit with one renders the whole photo (Vignette and Grain could render a part; 0.14.0). The brief's exports (XMP sidecars, CSV and JSON lists, the contact sheet) moved to 0.14.0 (Phil, 2026-12-06). No schema change. | Claude, at Phil's request, 2026-12-06 |

## 1. Goals and non-goals

Goals:

- Cull a large library fast, from a phone or a desktop, without importing it.
- Then edit: a light, non-destructive edit mode after culling (D-40).
- Keep every decision portable: a standard export (XMP, CSV, JSON) at any time.
- Be one binary and one data folder; trivially backed up and moved.

Non-goals (v1):

- Viewing and sharing galleries with others (Immich and PhotoPrism do that).
- Writing to the library, ever. That includes sidecars, renames, deletes and moves.
- Destructive editing. Edits come later, in edit mode, as recipes, never as new pixels in the library (D-2, D-40).
- Accounts and per-user permissions (D-3).

## 2. Invariants

Tests enforce these.

1. **The library's files are never changed.** Files under the library root
   are opened read-only. No code path renames, deletes or modifies anything
   there. The one thing photoRx may add is new files in the export folder
   the user chose, which may sit inside the library, never overwriting
   (D-36), with one exception: a file photoRx exported itself, unchanged
   since (its size and modified time as recorded), may be written over
   when the user chooses Replace or Save over (D-54); and so may a `.phrx`
   project being edited from its own steps, wherever it was made, while
   it is unchanged since it was opened (D-86). The project's original
   photo is carried over byte for byte (D-57). In production the library is also mounted read-only, as a second
   guard, with the export folder as a separate writable mount. At startup the server checks whether the library is writable
   (`statvfs`) and, if so, prints that the second guard is missing.
2. **No import.** The index mirrors the disk. A new file appears without a user
   action; a missing file is marked missing, never forgotten, so its decisions
   come back if it returns.
3. **Decisions outlive paths.** A rename or move keeps ratings, flags, labels,
   tags and notes (D-11).
4. **The cache is disposable.** Deleting `cache/` costs time, not data.
5. **No network calls at runtime,** no external fonts, scripts or analytics.
6. **Schema and file formats are versioned.** Old data folders always open.

## 3. Architecture

### 3.1 Process

```
browser / PWA / (later) Tauri window
        |  HTTP, token cookie
photorx serve  (axum, tokio)
   |-- api        JSON routes, auth
   |-- assets     embedded Svelte build
   |-- index      scanner, watcher, SQLite access
   |-- media      decode, thumbnail, preview, EXIF, RAF preview extraction
   |-- export     copy, sidecars, manifests       (MVP step 5)
        |                       |
  library (read-only)     data folder (read-write)
```

### 3.2 Repository layout (planned)

```
Cargo.toml            workspace
crates/
  photorx-core/    index, media, export; no HTTP
  photorx-serve/   axum server, embedded GUI
  photorx-cli/     the binary `photorx`: serve now; scan, export later (batch work)
web/                  Svelte 5 + Vite
docs/                 roadmap, hosting, decisions that outgrow this file
```

The prototype may start as a single crate and split when the CLI arrives.

### 3.3 Data folder

```
<data>/
  config.toml          the chosen library, the known ones, settings (D-41)
  photorx.db           SQLite, WAL mode: every decision (the first library's)
  backups/photorx-YYYY-MM-DD.db         its daily copies (D-24)
  libraries/2/photorx.db                each later library's own database
  libraries/2/backups/                  and its backups
  cache/thumbs/ab/<fingerprint>-g.jpg    grid tier, 512 px long edge
  cache/thumbs/ab/<fingerprint>-p.jpg    preview tier, 2048 px long edge
  xmp/<mirror of the library tree>       sidecars, on demand (D-4)
  exports/                             default export target
```

**Backups** (D-24): `VACUUM INTO` on a read-only connection, so a backup never
blocks culling. Daily while the setting is on (checked hourly), one file per
day, today's replaced by "back up now", the newest 14 kept; other files in the
folder are left alone. `photorx backup [--data DIR] [--out FILE]` does the same
from the command line. To restore: stop the server, copy the backup over
`photorx.db`, delete `photorx.db-wal` and `photorx.db-shm` if present, start
it. An older backup opens like any old database (migrations bring it forward).

Thumbnails are keyed by fingerprint, so a moved file keeps its cache. Rough size:
50 KB per grid thumbnail (5 GB at 100k photos), previews only for photos opened.

### 3.4 Scanner

Built for 100k files on a ZFS pool, where reading every byte takes hours but
listing every file takes seconds.

1. **Walk** (stat only): path, size, mtime, breadth first, so the top of the
   folder tree appears within seconds and fills in downward (D-37). The scan
   has its own thread and database connection; it reads a batch of folders
   (2,000 rows or 200 ms) from disk, then writes it in one short
   transaction, so requests never wait on it. Each folder's photos are
   written together, so a folder that shows is complete. A scan can cover
   the whole library or part of it: one folder's files, or a folder and
   everything below it.
2. **Read headers** (worker pool): EXIF (date, camera, lens, exposure,
   orientation, dimensions) and the fingerprint. Only the first and last
   256 KiB of each file are read.
3. **Thumbnails** (worker pool, priority queue): whatever is on screen jumps the
   queue; the open folder goes next; the rest warms in the background at low
   priority. Full-size JPEGs must be read whole, so a full warm of a large
   library is an overnight job, and that is fine because it is never blocking.
4. **Reconcile:** a path that vanished is marked `missing_since`. A new path
   that matches a missing row takes over that row (a move), keeping its id and
   decisions. The match is the same size, then the fingerprint when the old row
   has one, otherwise the same modification time to the nanosecond (which
   renames and `mv` keep). Until the header pass computes every fingerprint,
   most rows only have the mtime to go on. A new path never takes over a row
   whose file is still present (that is a duplicate).

**Watching:** inotify (the `notify` crate), one watch per directory, added as
the scan first reads each folder, so the library is walked once and photoRx
answers before the walk ends. Events are debounced (a scan 1.5 s after the
last change, at most 10 s after the first), and read-only events (access,
atime) are ignored and do not extend the wait, or making a thumbnail would
trigger a rescan. A burst rescans only what it touched: the folder of each
changed file, and the whole of each folder created, renamed or removed
(D-37). Requests made while a scan runs are queued and merged. A full scan
at startup, and then a safety-net full scan at 20 times the last one's
length (15 minutes to a day), catches what inotify misses: network
filesystems, changes while photoRx was stopped, folders past
`fs.inotify.max_user_watches` (the server says when it reaches the limit).
The GUI learns of changes by polling `GET /api/status` (every 5 s while the
page is visible, every second during a scan). Its `generation` counter goes
up when a scan adds, moves or loses photos and when the header pass reads
capture dates (reload the open folder); `tree_generation` goes up with each
batch a scan writes (reload the tree).

**Supported in v1:** JPEG, RAF and CR2 (embedded previews), PNG, WebP, TIFF, BMP. Listed
but shown as placeholders: other RAW formats, PSD, AVIF, glitchRx `.glrx`
projects. Hidden files, the data folder and `@eaDir`-style system folders are
skipped.

### 3.5 Images

- **JPEG:** libjpeg-turbo, decoding at 1/2, 1/4 or 1/8 scale straight from the
  DCT (much faster than decoding full size and shrinking), then a quality
  resize to the tier size.
- **RAF:** read the header, seek to the embedded JPEG, then as JPEG.
- **CR2** (Canon, added 2026-11-30 for Phil's 6D files): a TIFF file whose
  first IFD points at a full-size JPEG and holds the orientation. Other
  TIFF-based RAWs (NEF, ARW, DNG) keep previews in other IFDs; added per format
  when a real file is at hand. CR3 is a different container (ISO-BMFF) and needs
  its own reader.
- **Orientation** is applied when the thumbnail is made, so the browser never
  has to.
- **Color:** the source's ICC profile is copied into each thumbnail, and the
  browser color-manages it. Display P3 and Adobe RGB photos look right without
  converting pixels. (glitchRx's ICC code replaces this when it is shared.)
- **Loupe at 100%:** a JPEG's original bytes are served as they are; a RAF's
  embedded preview is served as is.
- **Limits:** a pixel-count cap before decoding (decompression bombs, the same
  hole glitchRx's `docs/hosting.md` lists).

## 4. Data model

SQLite, `PRAGMA user_version` for the schema version, migrations in code.

```sql
folders     (id, path UNIQUE, parent_id)
photos      (id, folder_id, path UNIQUE, size, mtime_ns, fingerprint,
             content_hash NULL, kind, width, height, orientation,
             taken_at, camera_make, camera_model, lens, iso, aperture,
             shutter, focal_mm, first_seen, last_seen, missing_since NULL)
decisions   (owner_id DEFAULT 1, photo_id, flag  -- -1 reject, 0 none, 1 pick
             rating 0..5, color NULL, title, caption, notes, updated_at,
             PRIMARY KEY (owner_id, photo_id))
tags        (id, parent_id NULL, name, UNIQUE (parent_id, name))
photo_tags  (owner_id, photo_id, tag_id)
collections (id, owner_id, name, filter_json, filter_version)
```

Paths are stored relative to the library root, so moving the whole library to a
new mount point is a config change. Every decision change also bumps
`updated_at`, which later lets exports be incremental.

## 5. HTTP API (prototype subset)

| Route | Purpose |
|---|---|
| `GET /` and assets | the embedded GUI |
| `GET /api/folders` | the root folder and its subfolders, with photo counts and totals |
| `GET /api/folders/{id}` | one folder and its subfolders: the tree, a level at a time (D-37) |
| `GET /api/folders/{id}/below` | every photo in the folder and below it, by capture date, as newline-delimited JSON in chunks (D-39) |
| `GET /api/photos?folder=&cursor=&limit=` | a page of photos with their decisions |
| `GET /api/photos/{id}` | one photo: EXIF, decisions, title, caption, notes, keywords |
| `GET /api/thumb/{id}?tier=g\|p` | thumbnail or preview (immutable, cached by fingerprint) |
| `GET /api/original/{id}` | the original bytes (loupe at 100%) |
| `GET /api/status` | scanning, progress (folders and photos found), change counters |
| `PATCH /api/photos/{id}` | set flag, rating, color, title, caption, notes; `keywords_add` and `keywords_remove` lists (D-66) |
| `PATCH /api/photos` | the same for several photos at once, all or none, each with its own change (D-22) |
| `GET /api/keywords` | every keyword with how many photos on disk have it (D-66) |
| `POST /api/keywords/rename` | `{from, to}`: rename a keyword and those under it everywhere; onto one that exists, a merge |
| `POST /api/keywords/delete` | `{path}`: take a keyword and those under it off every photo |
| `POST /api/keywords/of` | `{ids}`: the keywords on any of these photos (a selection), each with the ids that have it |
| `GET /api/keywords/photos?path=` | the photos (on disk) with a keyword or one under it: the filter |
| `GET /api/search?q=&folder=&below=` | the photos in a folder (or in it and below it) whose path, title, caption, notes, keywords, camera or lens match every word (D-68) |
| `GET`, `PATCH /api/settings` | the settings, with the library, export and backup cards |
| `GET /api/dirs?path=`, `POST /api/dirs` | list a folder in a place the folder browser may open (home, config's `browse`), or make one there (D-76) |
| `PUT /api/browse` | `{folders}`: the folders beyond home the browser may open; the desktop app's window only (D-76) |
| `POST /api/library` | switch the library (`{path}` from the folder browser, or `{known}`), then restart in place (D-41) |
| `DELETE /api/library` | delete a known library's database and backups (`{known}`), never its photos (D-42) |

Pages use a cursor, not offsets, so a 10,000-photo folder pages cheaply.

## 6. Access and deployment

- **Token** (copied from glitchRx): `--token`, `--token-file` or
  `PHOTORX_TOKEN`; a bare `--token` generates one and prints the full URL.
  `?token=...` sets an HttpOnly, SameSite=Strict cookie and redirects to the
  clean URL. Compared in constant time.
- **Local only:** `--host 127.0.0.1` and no token.
- **LAN / WireGuard:** `--host 0.0.0.0 --token`. The startup banner lists every
  address, as glitchRx's does.
- **PWA:** a manifest and icons, so it installs to an iOS home screen.
  Service-worker features need HTTPS; over plain LAN HTTP it still installs and
  runs standalone.
- **Production:** Arch LXC, systemd unit, env file, library bind-mounted
  read-only, data folder on its own ZFS dataset (snapshot it). On bare metal the
  unit's `ReadOnlyPaths=` gives the same second guard without a container.
  A Docker/Podman image as well, since the brief says container.
- **Phil's production** (2026-12-01, ROADMAP 2.1; `docs/hosting.md` section
  2): his personal prod, in the LXC that runs glitchRx, set up exactly as
  glitchRx's (its `docs/hosting.md` section 8): runs as `phil`, the unit in
  the docs, cloned from GitHub and built there, LAN and WireGuard only, no
  tunnel. Port 4242 beside glitchRx's 2323 (D-15). `--root
  /home/phil/media/photography`, a read-only bind mount of
  `/samizdat/photography`; the export folder `/home/phil/media/photorx`, a
  writable bind mount of `/samizdat/photography/photorx` (D-36). Friends and
  testers will get a separate beta server, holding nothing personal, later.
- **Desktop:** a Tauri wrapper, as `glitchrx-desktop`, later.
- **Dev:** `photorx serve --root ~/Pictures --data ./data --host 0.0.0.0
  --port 7979 --token`. `./data` is gitignored.

## 7. GUI

Layouts go through an options round before they are built
(`~/.claude/feature-design.md`). This section lists what must exist, not where.

Views:

- **Folders:** the tree as it is on disk, with counts. Opening a folder shows
  its subfolders that hold photos as a list above its own photos, so a folder
  with no photos of its own (`upload/`) leads somewhere (Phil, 2026-11-30;
  built in phase 0). On a phone, the back arrow goes up one folder.
- **Grid:** thumbnails of one folder or one filter. Virtualized (only visible
  rows are in the page), so "all 100k photos" scrolls as smoothly as one folder.
  Badges for pick, reject, stars and color on each cell (D-28).
- **Stacks** (Phil, 2026-11-30): files of the same shot (`DSCF0007.RAF` and
  `DSCF0007.JPG`, same folder and base name) show as one cell. A decision on a
  stack applies to the stack. A small format label on the cell says what it
  holds; Phil's first idea is `JPEG`, `RAW`, `TIFF`, `JPG+RAW`. The wording and
  look get a visual review when it is built (phase 2), and the loupe needs a
  way to switch between the stack's files.
- **Loupe:** one photo, full screen, prev/next, pinch and 100% zoom.
- **EXIF panel** (Phil, 2026-11-30): a toggle in the loupe shows the photo's
  EXIF (date, camera, lens, exposure, dimensions, file name and size). It
  follows the photo as you move, and stays open or closed until toggled.
  Built in phase 1: an info button (and the I key) in the loupe's header opens
  a card of the details; open or closed is remembered per device.
- **Compare:** two up, side by side (MVP step 2 or 3).
- **Filter bar and smart collections** (MVP step 3). The filter rows (flag, colors, stars, keyword) and the Find sheet (D-68) are built; smart collections are postponed.

Culling keys (Lightroom-like, because they are familiar; D-5):

| Key | Action |
|---|---|
| P / X / U | pick / reject / clear flag |
| 0 to 5 | stars |
| 6 / 7 / 8 / 9 | red / yellow / green / blue label |
| Shift + 6 | purple label (D-28) |
| Shift + P / X / U / 0-5 | apply once and advance, whether auto-advance is on or off |
| Left / Right | previous / next (in the grid, Up / Down by row, Home / End) |
| Space or Enter | toggle grid and loupe |
| Escape | close the loupe; in the grid, clear the highlight |
| Ctrl+A (Cmd+A) | in the grid, select every photo shown (D-68) |
| Shift + arrows | in the grid, grow the selection from where it began (D-68) |
| / | open Find, the cursor in its field (D-68) |
| Z | 100% zoom |

Auto-advance is a visible toggle; whether it is on by default is a UI call for
Phil. Phone gestures (swipe to move, a gesture for pick) are decided in the
options round.

States to cover for each view: empty library, scanning, thumbnail not yet made,
unsupported file, missing file (moved or unmounted), 10,000-photo folder,
320 px phone to wide desktop, light and dark, touch / mouse / keyboard.

Style: D-18 to D-21. Stars are visible on grid cells and in the loupe (D-5).

## 8. Metadata (MVP step 4)

Keywords are hierarchical (`places/philly`). Title, caption and notes are plain text. All of it lives
in SQLite, never in the file.

Schema 6 (D-66): `keywords (id, path)`, the path unique without regard to
case (SQLite's `NOCASE`, ASCII letters); `photo_keywords (owner_id,
photo_id, keyword_id)`; `photos.keywords_read`, when the file's own
keywords were read in. A keyword is cleaned before it is stored: levels
split on `/`, trimmed, runs of spaces made one, empty levels dropped; at
most 10 levels of 100 characters. Title 200 characters, caption 2,000,
notes 10,000; an empty text is no text. Removing a keyword from a photo
removes exactly it, never those under it; a keyword no photo has is
dropped. Rename and delete act on a keyword and everything under it.
Photos that have gone missing keep their keywords but are left out of the
counts.

## 9. Export (MVP step 5)

**Selects:** the current filter's photos to an output folder.

- Copy by default. A clone (`copy_file_range`, which ZFS 2.2+ can turn into a
  block clone that takes no extra space) is tried first.
- Hard links only work when the output is on the same mount as the source, which
  a read-only bind mount prevents; offered only when it can work.

**XMP sidecars:** on demand (D-4), into `<data>/xmp/`, mirroring the library tree
and named `<file name>.xmp` (D-13). Nothing is ever written next to the
originals; in production the library is read-only anyway. The export screen says,
in plain words, that the sidecars were saved in the data folder, not with the
photos, and gives the command for anyone who wants them there. It copies only
files that do not exist yet, so a sidecar another program already keeps beside a
photo (darktable keeps its edit history in one) is never replaced:

```
rsync -av --ignore-existing <data>/xmp/ <library>/
```

Mapping (D-12; photoRx's own choices, using standard fields where one fits):

| photoRx | XMP |
|---|---|
| Stars | `xmp:Rating` 0 to 5 |
| Pick / reject | `photorx:Flag` = 1 / -1 |
| Color | `xmp:Label` = red / yellow / green / blue / purple |
| Keywords | `dc:subject` (flat: each keyword and each of its levels) and `lr:hierarchicalSubject` (levels joined by `\|`, D-66) |
| Title / caption | `dc:title` / `dc:description` |
| Version | `photorx:Version` = 1 |

Notes are never exported (D-66), so they are not in a sidecar (corrected
0.14.0, D-71; the first table said `photorx:Notes`). photoRx's namespace
is `https://github.com/philcifone/photorx/xmp/1.0/`. Every sidecar carries
`photorx:Version`, so the format can change without breaking old exports.
A sidecar is written only for a photo with something to say; one that has
nothing now loses its old sidecar in `<data>/xmp/`, which photoRx keeps
matching. Photos whose file is missing are skipped.

**Lists** (manifests; Export's List, 0.14.0, D-71): the photos in view, in
their order, downloaded as CSV or JSON. Version 1's fields, in this order:

| Field | What |
|---|---|
| `path`, `name` | The file, relative to the library, and its name |
| `flag` | `pick`, `reject` or empty |
| `stars`, `color` | 0 to 5; red, yellow, green, blue, purple or empty |
| `title`, `caption`, `keywords` | As written; keywords with their levels (`travel/dc`) |
| `taken` | `YYYY-MM-DD HH:MM:SS`, the camera's local time |
| `camera`, `lens`, `shutter`, `aperture`, `iso`, `focal_mm` | From the file's header |
| `width`, `height` | In pixels, as shown (after the orientation) |
| `edited`, `missing` | `true` or `false` |

- JSON: `{"photorx_list": 1, "exported": "<UTC time>", "photos": [...]}`,
  one object per photo with the fields above, keywords as an array, an
  empty field as `null`.
- CSV: RFC 4180, UTF-8, a header row with the field names, keywords
  joined by `; `. A CSV has nowhere to carry a version, so its header is
  the contract: read columns by name; a later version only adds columns
  at the end, recorded here.
- Notes are never in a list (D-66).

**Contact sheet** (Export's Sheet, 0.14.0, D-73): the grid's cells in
view (a stack once, by the photo on top), as a PDF written by photoRx
itself. Letter or A4, portrait or landscape, columns (1 to 12) and rows
(1 to 16) a page, the margin (0 to 2 inches, set in mm or inches), file
names under each photo (on or off), and a heading and a smaller
subheading on each page (either empty for none; they start as the
folder's name and the date), each in a font of its own (D-75); the page
number at the foot. The cell size follows from these and is shown while
choosing. Each photo is its grid thumbnail, edit included, embedded as it
is (a JPEG, its ICC profile kept); one that cannot be read is a gray box.
Names and page numbers are in Outfit. The fonts are embedded (only the
letters used), so the sheet looks the same anywhere and its text can be
searched and copied; a letter the font lacks prints as `?`. Helvetica,
when chosen, is the reader's own and covers Latin-1 only. Up to 2,000
photos a sheet.

## 10. glitchRx: two apps in step

There is no handoff (D-65): each app opens only its own files. A photo
reaches glitchRx as an export from photoRx.

Keeping the apps in step (D-9): shared crates for the server shell, codecs and
recipes, and a shared Svelte package for the UI kit and tokens. Until then, a
change to a copied piece is noted in both projects' CHANGELOGs.

## 11. Phases

The order of the work from phase 2 on is in `ROADMAP.md` (reorganized
2026-12-01); this table is kept as the record of phases 0 and 1.

| Phase | Scope | Status |
|---|---|---|
| 0, prototype | Serve `~/Pictures` read-only: scan, folder tree, grid, loupe, JPEG + RAF previews, token auth, LAN. Plus pick / reject, color labels and stars from the keyboard, stored in SQLite, so a real cull pass can be tried. No watching yet (scan at startup + a rescan button). Plain styling. | Done 2026-11-30: browse, grid with cell dividers, loupe, auth, CR2, subfolders, culling keys with a provisional cull bar and grid badges, move relinking, read-only mount check. Awaiting Phil's review |
| 1 | MVP step 1 done properly: EXIF header pass and the EXIF panel, watcher, virtualized grid, PWA, styling per the confirmed preset | Built 2026-11-30: header pass (EXIF + fingerprints, schema v2), capture-date order, info panel, ICC in thumbnails, watcher with live GUI reload, virtualized grid, PWA. Top bar and theme toggle (D-21). Open: the real app icon |
| 2 | Culling done properly: phone gestures, auto-advance, compare, badges and their options round | |
| 3 | Filters and smart collections | |
| 4 | Keywords, title, caption, notes | |
| 5 | Export: selects, XMP, manifests | |
| 6 | Extract shared crates with glitchRx (D-9); the handoff was dropped (D-65) | |
| Later | Other RAW previews, full RAW decode, recipe edits, duplicates, multi-user, Tauri app, CLI batch commands, reading existing XMP sidecars into the index | |

### Phase 0: deviations from this spec

- One crate, not three (allowed by 3.2).
- Fingerprints were made when a thumbnail was first shown, not by a header
  pass (fixed in phase 1: the header pass makes every fingerprint).
- Thumbnails did not carry the source's ICC profile (fixed in phase 1:
  thumbnails v2 embed it; Adobe RGB and Display P3 checked on real files).
- A folder's photos come in one response, without paging, and the grid is not
  virtualized (phase 1: the grid is virtualized. The single response stays: about
  80 bytes a photo, so 100 KB at 1,237 photos and under 1 MB at 10,000. Paging
  waits until "all photos" views make it matter).
- Thumbnails are cached by the browser for an hour, not forever under
  fingerprint URLs.
- Culling worked in the loupe only (phase 2: the keys work on the grid's highlight, option A).
- The top bar was a plain bar, not the family hanging-tab pattern (phase 1: built, D-21).
- Phase 1: installable as a PWA (manifest, icons, iOS meta tags), without a
  service worker, which browsers allow only over HTTPS or on localhost. The
  manifest and icons are served without the token, as in glitchRx. The icon is
  an aperture since 0.14.0 (D-79).
- Added beyond the plan: CR2 previews, the subfolder list, cell dividers.

## 12. Testing and quality

Gate (`just check`): `cargo fmt --check`, `cargo clippy -- -D warnings`,
`cargo test`, `svelte-check`, `vitest`. Required tests from phase 0:

- No write to the library: the test suite runs against a fixture library made
  read-only, and every operation must succeed.
- Reconcile: rename, move, delete, re-add, duplicate.
- RAF preview extraction on a small fixture; a truncated file fails cleanly.
- Auth: no token, wrong token, cookie, `?token=` redirect.

## 13. Out of scope for now

Cloud sync, face recognition, maps, AI tagging, video.

## 14. Open questions for Phil

None at the moment. (The purple key was settled as Shift + 6, D-28.)

## 15. Edit mode (planned: 0.6.0 and after; D-40, D-45)

A draft, written 2026-12-03 at Phil's request; Phil's answers of the same
day are folded in (D-47). What is left is the options round for the
layout (15.6).

### 15.1 What it is

Cull, then edit (D-40): a light, non-destructive photo editor inside
photoRx, professional in look (D-45), for the handful of adjustments Phil
makes to most photos. Not a raw developer (yet, 15.9), not layers, not
retouching, not a second glitchRx. The library is never written (section
2); an edit is a list of **steps** replayed on the original.

### 15.2 Tools

| Tool | Source | What it does |
|---|---|---|
| Levels | glitchRx `levels` | Black and white points, midtone gamma, output black and white; all channels or one. |
| Curves | glitchRx `curves` | A tone curve through up to 16 points; all channels or one. |
| HSL | glitchRx `hsl` | Hue, saturation, lightness, by color range. |
| Color balance | glitchRx `balance` | Shadows, midtones, highlights pushed toward a color. |
| Invert | glitchRx `invert` | Seven ways, as GIMP has them: negative, linear, value, hue, saturation, lightness, solarize. glitchRx's eighth mode (samples) is a glitch and is not offered. |
| Exposure | photoRx `exposure` | Brightness in stops (EV), -5 to +5: +1 doubles the light, worked in linear light. |
| White balance | photoRx `whitebalance` | Temperature (blue to amber) and tint (green to magenta), -100 to +100: gains on red, green and blue in linear light, a gray keeping its brightness. |
| Hue EQ, Neutrals EQ | photoRx `hueeq`, `neutralseq` | D-67: Hue EQ's three curves and Neutrals EQ's two, each the Curves step's text (`IN:OUT/...`, 0 to 255), 128 no change. **Hue, Saturation, Brightness** run round the hue circle of OKLCh (0 to 255 once round, 0 degrees at both ends; the curve wraps, Steffen's tangents): up to 60 degrees of turn, twice the chroma or none, half the brightness again or half of it, each scaled by chroma (none below 0.002, full from 0.04), so grays never move. **Neutrals EQ** (Phil, 2026-12-05; a tab of Hue EQ until the release) holds `temperature` and `tint`, along OKLab brightness from black to white (the Curves step's line), tinting grays toward amber (65 degrees) or blue, magenta (330) or green, up to 0.06 chroma, fading out as chroma reaches 0.1. Values read as sRGB; a color pushed past sRGB is clipped. Each a step with a tab per curve (option A), a wide editor, the photo's colors behind each curve (rx-develop's `spread`) and a pipette that puts a point where a color picked on the photo sits (rx-develop's `place`). |
| Vibrance | photoRx `vibrance` | D-67: `vibrance` and `saturation`, -100 to 100, in OKLab, lightness and hue kept. **Saturation** multiplies every color's chroma by 1 + s (twice at 100, none at -100). **Vibrance** multiplies it by 1 + v x (1 - c / 0.2)^2 (up to twice for a near-gray, nothing from chroma 0.2), and, for plus, holds skin hues back (centered on OKLCh 60 degrees, 30 either side, smoothstep; 40% of the boost kept at the middle). A color pushed past range (below 0, or above 1 on a finished picture; before rx-raw's tone curve only below 0) is eased back along its own chroma (bisection) rather than clipped per channel, so hue holds. The Raw bar's Vibrance and Saturation are the same engine. |
| Dehaze | photoRx `dehaze` | D-67: `amount`, -100 to 100, the dark channel prior (He, Sun and Tang 2009), in linear light. Measured on a grid of the whole picture, at most 600 px on the long side (block means): the dark channel is each cell's lowest channel, eroded over a square of 0.02 of the long side; the haze's color is the mean of the top 0.1% of it; the haze map is 0.95 x the dark channel of the grid over that color, refined by a guided filter (reach 0.05 of the long side, edge 0.03) guided by brightness over the haze's color. Each pixel reads the filter's coefficients bilinearly from the grid and applies them to its own brightness, so the map follows edges at any size and previews, zoomed patches and exports agree. Plus: `(I - A) / max(1 - amount x haze, 0.1) + A`. Minus: a veil toward the haze's color, 0.2 to 0.6 of the way by the haze map, times the amount. The Raw bar's Dehaze is the same engine, its grid taken from the sensor through white balance, highlights and the color matrix. About 0.05 s on a preview. |
| Detail EQ | photoRx `detaileq` | Phil's "clarity" (D-67, option B, replacing the unshipped `localcontrast`): a curve `detail` across the size of detail, the largest at 0 (2^7 x `FINEST`, about a tenth of the long side) to the finest at 255 (`FINEST`, 0.0008 of it), evenly in doublings; 128 no change, the top 4 times the detail, the bottom none. The brightness is split by edge-avoiding à trous wavelets (5 x 5 B3 taps 2^j apart, each weighted `exp(-(difference / 0.05)^2)`), level j holding detail of 2^j to 2^(j+1) px; each level's gain is the curve's height at its size as a share of the long side (held past the ends), so previews match exports; levels past the curve's largest size or past the last moved are not computed. `midtones` (0 to 100) spares the darkest and brightest tones. The same change added to red, green and blue. About 0.15 s on a 2048 px preview and 1.5 s on 24 MP with every size moved (16 threads). |
| Sharpen and noise | photoRx `sharpen` | One tool, two sides: a guided filter smooths grain while sparing edges (`noise`), then an unsharp mask on brightness brings out detail (`sharpen`, `radius`). Set together, since each works against the other. |
| Straighten | photoRx `straighten` | A turn (`angle`, degrees): a homography, enlarged just enough to leave no empty corners, so the size stays (D-56). |
| Perspective | photoRx `perspective` | Tilts up or down (`vertical`) and sideways (`horizontal`), as if the camera had pointed differently: a homography, enlarged just enough to leave no empty corners, so the size stays (D-56). |
| Crop | glitchRx's `[crop]` | The part kept, as shares of the photo, framing the finished picture (`crop_result`, D-56). |

The first five are glitchRx's Adjust group and its invert, used as they
are (D-45). Every step has an opacity from the first release (D-47).
Masks come in 0.8.0 (D-64), from glitchRx: its mask engine is in `glitchrx-core`
already, so the work is bringing its mask tools across, so the two apps
mask the same way (Phil: sister apps, photoRx's edit mode should look and
feel like glitchRx).

### 15.3 Where an edit lives (D-45)

- **In the data folder,** as a Lightroom catalog keeps its edits: a table
  `edits` (owner, photo id, the setlist as TOML, the editor's own list as
  JSON, when changed), keyed by photo id like decisions: a moved file
  keeps its row (D-11), so it keeps its edit. The setlist holds the steps
  that render (switched-on ones); the editor's list also keeps steps
  switched off, their names and grouping, and comes back as it was left.
  Schema version 5. API in glitchRx's JSON shapes (D-50): `GET`, `PUT`
  (`{recipe, state}`; the recipe is checked and written as a setlist
  before anything is saved; no steps and no list removes the edit) and
  `DELETE /api/photos/{id}/edit`; `POST /api/photos/{id}/preview` renders
  an unsaved recipe on the cached preview (or the original), for the live
  view; `POST /api/photos/{id}/histogram` counts the picture reaching a
  step, for levels and curves (with `colors`, also the photo's colors as
  Hue EQ and Neutrals EQ weigh them, D-67); `POST /api/photos/{id}/color`
  reads the color reaching a step at a spot on the picture as shown, for
  their picker; `GET /api/effects` lists the tools as
  glitchRx lists its effects. The photo lists carry `edited` (when the
  edit changed), which the page adds to thumbnail URLs. Undo for edits as
  for decisions: in memory, per visit. An edit the server cannot read (a
  setting this build does not know) is never saved over: the editor says
  so, shows "Not saved", and keeps the stored edit as it was; its
  thumbnail falls back to the photo as it is, uncached.
- **A `.phrx`** is the portable form: saving or sharing an edit, archiving
  and backing it up, moving work between the server and a desktop app.
- **Exports** render the edit into a new file in the export folder (or a
  download, or the phone's share sheet), never over anything but
  photoRx's own unchanged exports (D-54).
- Thumbnails and the photo view show the edited photo; the cache key adds
  a hash of the setlist, so an edit changes its thumbnail at once.

### 15.4 The engine

- `glitchrx-core`, from the public glitchRx repository, pinned to a tag
  (D-45), as a Cargo git dependency; a local path override while both
  change together. glitchRx's own code is not changed during this work.
- glitchRx's reader refuses a setlist with an effect it does not know, so
  photoRx reads the setlist itself (`edit/steps.rs`): its own steps
  (marked `owner = "photorx"`) are taken out, the rest read by glitchRx's
  own reader, and the two kinds run in the setlist's order on the same
  raster: glitchRx's in `glitchrx-core`, photoRx's in `rx-develop` (D-55),
  each blended at its opacity.
- Tools that reach across pixels (sharpening, noise) are set in the
  photo's own pixels. A preview or thumbnail is smaller than the photo,
  so it renders at the photo's scale (glitchRx's `Units`, the full size
  beside the canvas): the photo's long edge comes from the index, or for
  a RAF from its embedded JPEG's header until raw development (0.7.0).
- The raster is glitchRx's: 8-bit RGB, upright, its color profile kept
  aside and written into exports. Edited photos are decoded with
  `glitchrx-core`'s decoder, so a setlist renders the same in both apps
  (glitchRx's determinism rules, its SPEC 3.3).
- Previews render at the photo view's size while sliders move; the full
  size renders for export and for zoom past the preview.
- 8-bit is enough for JPEGs and moderate edits; strong curves on smooth
  skies may band where a 16-bit editor would not. Accepted for the first
  release; a wider raster belongs with raw development (15.9).

### 15.5 The format

- One setlist format for both apps (D-27): glitchRx's TOML (`format = "glitchrx-setlist"`, version 10 in glitchRx 0.4.2; it reads `[[step]]` and the older `[[jam]]` alike), with
  photoRx's steps among its steps. glitchRx writes them `[[jam]]` (and
  reads the older `[[step]]`); photoRx writes through glitchRx's own
  writer (`Recipe::to_toml`), so its files are exactly glitchRx's.
- Each photoRx step carries `owner = "photorx"`, so a later glitchRx can
  show it locked ("only editable in photoRx") without knowing the tool,
  and photoRx shows glitch steps locked the same way. The crop is glitchRx's
  recipe-wide `[crop]` with `crop_result = true`; the turn and tilts are
  photoRx's `[frame]` beside it (D-59).
- **`.phrx` and `.glrx` are one container** (D-45): the same zip and
  entries (glitchRx SPEC 8.1), with `mimetype` `application/vnd.photorx.project`
  and `format = "photorx-project"` in `project.toml`. Each app reads both
  and writes its own. glitchRx removes the location from the original
  inside; photoRx keeps it (D-60). photoRx's may hold a RAF original (D-57).
- A `.phrx` opens only in photoRx, and a `.glrx` is edited only in
  glitchRx (D-65); photoRx shows `.glrx` files in the grid as pictures.

### 15.6 The GUI (an options round first)

- **The mode switch** (D-49): the green tab is Edit, and Export moves to
  the filter rows; in edit mode the green tab is Export and the back
  chevron leaves. **Layout** (option A, Phil, 2026-12-04): glitchRx's: the
  photo, the steps column beside it, the tool groups' rail at the right
  edge, a strip of the folder's photos below; on a phone the photo above,
  the steps in a sheet, tools from a tab at the edge.
- **glitchRx's editor, copied** (D-50): its step cards (numbered, the
  on/off switch, fold, More info, move, duplicate, remove), its controls
  (sliders with number boxes, levels with its histogram and handles,
  curves with channel tabs and histogram, HSL's color dots), list editing
  (hold a card: select several, drag to reorder, rename, duplicate,
  remove), the desktop tool rail, and on a phone the add tab at the edge
  and the steps as a bottom sheet with a grabber. Undo, Redo and
  hold-to-compare sit in the top bar, as in glitchRx. Steps of tools
  photoRx does not offer are left out of the list (each app edits only
  its own files, D-65).
- **Moving between photos** (Phil, 2026-12-04): the arrows sit at the
  ends of the strip, off the photo; on a phone, a row under the photo with
  the arrows and the photo's place ("5 of 860").
- **Geometry tools** (D-56, D-58): Crop in the Canvas card opens the crop
  screen, whose modes are Crop, Straighten and Perspective, with ruler
  dials. The turn and tilts are the edit's frame, not steps (D-59).
- **Phone:** the photo above, the controls in a sheet below.

### 15.7 Export

glitchRx's export, copied (D-53): the green tab in edit mode opens its
sheet. One name at the top (suggested: the name the photo's edit was
last exported under, else `NAME-edit`); TIFF, PNG, JPEG, WebP or AVIF
with glitchRx's settings, or DNG (D-63), remembered per browser; **Download**, or
**Save** into the export folder in Settings (or one chosen in the folder
picker), with the setlist beside it if asked; Download setlist and Load
setlist. The edit renders on the photo decoded at full size (a RAW's
embedded JPEG until 0.7.0) with a progress pill over the photo ("Step 2
of 3", then "Encoding") and Cancel. On a phone the finished file waits in
the pill for a tap: the share sheet, or over plain HTTP the save viewer
(press and hold to save to Photos). A taken name asks Keep both,
Replace or Cancel, and files are claimed with
`create_new`. Replace, and glitchRx's **Save over** card at the top of
the sheet (the last file saved, same format and settings, current steps),
write only over files photoRx exported itself and that are unchanged
since (D-54): a `written` table records each file saved (path, photo,
format and settings, size, modified time). A replaced file is written
beside it under a hidden name, then renamed over it in one step. Save
next to original stays out: your photos' folders are written only when
you choose one. Routes: `POST /api/photos/{id}/export` (a download link),
`/save-to`, `/suggest`, `GET /last-save`, `POST /save-over`; `GET /api/exports/{job}` and `POST .../cancel`;
`/api/downloads` (links need no token: the 128-bit id is the secret);
`/api/recipe/to-toml` and `/from-toml`.

**Project** (D-57): the sheet's Picture or Project switch, as glitchRx's.
A project is a `.phrx` (15.5) and saves like a picture, by Download or
into a folder, as the export format `phrx`; its progress reads "Packing
the project". JPEG, PNG, TIFF and RAF photos.

### 15.8 Slices

The fun ones first (Phil, 2026-12-03: levels, curves, HSL and every
invert, to play with early):

1. The engine and the Edit tab: the `edits` table, setlist reading and
   rendering, the step list, with levels, curves, HSL, color balance and
   invert, and opacity.
2. Export of the edited photo.
3. photoRx's tools: exposure and white balance, then sharpening with
   noise reduction.
4. Geometry: crop, straighten, perspective.
5. `.phrx` save and open (D-57).

Then 0.7.0, RAW and DNG (15.9); then masks (0.8.0). The glitchRx
handoff was dropped (D-65).

### 15.9 RAW and DNG (0.7.0, right after edit mode; D-47)

Decided in D-60 (brief `docs/briefs/raw-and-dng.md`) and built as D-61
to D-63; the shared crate is
`crates/rx-raw` (its README). The research notes below are as written
before the brief.

Today photoRx shows a RAW by the JPEG inside it, and an edit would apply
to that JPEG. Phil, 2026-12-03: real raw work as soon as the first edit
release is done; working with DNG, exporting it, and editing raw files
matter most. The library holds many RAF and CR2 files.

- **Raw decoding as its own shared crate,** depending on neither app,
  used by photoRx first and by glitchRx when it takes it up in its own
  release. That keeps D-45's rule while the feature lands in both. The
  order against glitchRx's 16-bit release is in D-48.
- **The decoder leans Rust** (Phil, 2026-12-04): `rawler` first, if it
  handles the X100V's X-Trans RAFs well; LibRaw only if it does not.
- **No conversion to DNG first:** every raw has to be decoded either way,
  and a decoder reads RAF, CR2 and DNG alike. DNG is then an export
  format (a RAF or CR2 written out as DNG, into the export folder, never
  over the original) as well as one to read.
- **Research for its brief:** the decoder (`rawler`, the pure-Rust library
  behind dnglab, which also writes DNG, or LibRaw through C), its license,
  and Fujifilm's X-Trans sensor; a raster wider than 8 bits before the
  steps, which glitchRx's tools would need to accept (a later glitchRx
  change), or a development step that hands them 8 bits.

### 15.10 Out of scope for the first release

Masks (later, from glitchRx), layers, retouching and healing, presets,
batch edits (copy an edit to many photos: a strong candidate soon), raw
development (0.7.0), 16-bit output, lens corrections.

### 15.11 Decided (D-47, Phil, 2026-12-03)

1. The mode switch: an Edit tab like the Export tab; the options round
   settles the layout.
2. Opacity in the first release; masks later, from glitchRx.
3. Names: Edit, Steps, and the tools' plain names (Phil may rename them).
4. `owner = "photorx"` on photoRx's steps; straighten and perspective
   stored with the crop.
5. RAW and DNG right after the first edit release, as a shared crate.
6. Slices: the fun tools first (15.8).
