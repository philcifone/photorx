# Vocabulary

Shared terms for Photoraxia (the project) and photoRx (the app, binary `photorx`), so we can name things precisely. Grouped by topic.
It grows as the project does.

## Your words and the standard ones

A two-way map: the word in the brief, and the term you'll see in docs, code and
other tools.

| In the brief | Standard term | Note |
|---|---|---|
| "land" | **LAN** (local area network) | Your home network. |
| "gooey" | **GUI** (graphical user interface) | |
| "broadcast on my network" | **listening on 0.0.0.0** / **serving on the LAN** | The server accepts connections on every network interface. "Broadcast" in networking means one packet sent to every machine at once; being *discoverable* by name (like a printer) is **mDNS** (Bonjour, Avahi). |
| "token off" / "token auth based access" | **token auth** (a shared secret) | One password for everyone, kept in a **cookie** after the first visit. Not per-user accounts. |
| "pick ins" | **picks**, **selects** | "Picks" for the flag, "selects" for the set of picked photos. |
| "pull an image" | **export**, then **open** in glitchRx | A photo reaches glitchRx as an export. The **handoff** (opening one app's file in the other) was dropped (D-65): each app opens only its own files. |
| "copy picks" | **copy photos** / **export the selects** | Copying the image files of a filter to another folder. "Picks" is one flag; a filter can hold more than picks, so the button names what it does. |
| "set up the server" | **deploy**, **production install** | The **server** is the `photorx` program itself, not a machine: it runs wherever it is started (today, the dev instance on this machine). Deploying puts it on the LXC to run for good. |
| "David" | **dav1d** (said "dav-one-d") | VideoLAN's AV1 decoder, which photoRx uses to read AVIF photos. Voice dictation hears "David". |
| "layers" (in an edit) | **steps** | An edit is a list of steps, each working on the result of the one before. Layers (Photoshop's) sit side by side and blend; steps run in order. glitchRx calls them jams in its UI. |
| "batch culling" | **batch culling**, **multi-select** | Selecting several photos and deciding on all at once. Moving one highlight with the arrow keys is **keyboard culling**. |
| "pixel" (a tool group) | **detail** (Lightroom, darktable) | photoRx's name for the group holding sharpening and noise reduction (D-52). Other apps call it Detail. |
| "contact sheet" | **contact sheet**, **proof sheet** | A page of small prints of many photos with their names, as darkrooms made from a roll of negatives; today, usually a PDF. |
| "jams", "steps and jams" | **steps** (photoRx), **jams** (glitchRx's UI) | The same thing: one effect in the list. Inside glitchRx's code they are `steps`; its pages say jams. photoRx's copy of the editor says steps. |
| "skeleton code" | **vendoring** (copying a dependency's source into your repository) | What photoRx did with glitchRx's editor (D-50): a copy, marked with where it came from, kept close to the original so changes can be carried across. The tidier end state is a **shared package**. |
| "tar wrapper" | **Tauri** | A toolkit that wraps a web app in a desktop window with a native app icon, using the system's web view. glitchRx has one (`glitchrx-desktop`); photoRx's is planned for later (D-7). |
| "copy effects" | **copy and paste settings** (Lightroom: Copy Settings, Sync) | Putting one photo's steps on others. Different from **batch editing**, which changes many photos at once from one set of controls. |
| "keyboard highlight" | **cursor** (in the grid), **focus** | The outline the arrow keys move. With selection (D-51), the arrow keys move the selection itself, as in Finder, so there is no second highlight. |
| "picker" | **loupe** | The one-photo view. (A **picker** elsewhere is a small chooser, like a color picker or a file picker.) |
| "batch mode" | **select mode** (Google Photos, iOS Photos) | The grid's state where taps select instead of open; entered with a **long press**, left with Done or by deselecting the last photo. The row of buttons that appears is an **action bar**. |
| "options decision page" | **options round**; the page is a **decision record** (an ADR, architecture decision record, is the text-only kind) | A page of choices drawn as mockups, the recommended one outlined, sent before building. Each round is kept as plain HTML in `docs/options/`, named by date and release, beside the brief it settled (`docs/briefs/`). |
| "straighten as part of the crop" | **frame** (Lightroom: Crop & Straighten; Photos: Crop) | The edit's turn and tilts, kept with the crop as `[frame]` in the setlist rather than as steps in the list (D-59). |

## Icons (approved 2026-11-30)

Lucide at stroke 1.75. One icon, one meaning, everywhere.

| Icon | Meaning |
|---|---|
| Flag | Pick (tap the badge to clear it) |
| Flag with a slash | Reject |
| Circle with a slash | Unflagged (the filter; approved 2026-12-01) |
| Colored dot | Color label |
| Star | Rating |
| Info (i in a circle) | Photo info panel in the loupe (key I) |
| Refresh arrows | Rescan the library (spins while scanning) |
| Moon / Sun | Switch to the dark / light theme (shows where it goes) |
| Gear | Settings |
| Check | Done (closes a sheet or dialog; ends select mode) |
| Eye | View: the photo view over the selected photos (select mode's bar; provisional) |
| Chevron left | Up one folder (phones); in edit mode, back to the photos |
| Download (arrow into a tray) | Export: the photos in view (filter rows), or in edit mode the edited photo (the green tab) |
| Pencil with sparkles | Edit: the green tab in the top bar and in the photo view, key E (Phil, 2026-12-04; was the sliders) |
| Bar chart, S curve, palette, sun and moon, eclipse | Edit mode's tools: levels, curves, HSL, color balance, invert (glitchRx's icons) |
| Sun, palette, grid | Edit mode's tool groups: Light, Color, Pixel (D-55; Phil, 2026-12-04) |
| Chart with a spline | The EQ shelf: Zone EQ, Detail EQ, Hue EQ, Neutrals EQ (Phil, 2026-12-05; glitchRx's EQ icon); also Neutrals EQ's own, for now |
| Toolbox | A step card's Toolbox: opacity and mask, folded (Phil, 2026-12-05) |
| Aperture, thermometer, focus | Edit mode's own tools: exposure, white balance, sharpen and noise (provisional) |
| Square in a square | Detail EQ (D-67; Local contrast's, Phil's pick) |
| Rainbow | Hue EQ (Phil kept it at the rename, D-67) |
| Droplets | Vibrance (provisional, D-67) |
| Haze (sun over lines) | Dehaze (provisional, D-67) |
| Sliders up and down | Zone EQ (provisional, D-67; glitchRx's Bass/treble icon) |
| Half-filled circle | Zone EQ's map key (provisional, D-67) |
| Lightbulb | The Lighting step (D-78; Phil, 2026-12-06) |
| Aperture (green disc, cream lines) | photoRx's app icon (D-79; Phil, 2026-12-06) |
| Aperture | The Raw toolbox card, and in the Raw toolbox the key that closes it, keeping the settings (Phil, 2026-12-05) |
| Folder plus | New folder (folder browser) |
| Magnifier | Find: the Find sheet, key / (D-68) |
| Stacked pictures | All photos, at the head of the folder list (D-68), and "View all pictures in this folder" |

## Culling

- **Culling.** Going through a shoot to decide which photos to keep, work on or
  ignore. Photoraxia's main job.
- **Flag: pick, reject, unflagged.** A three-way mark per photo. A reject is a
  mark, never a delete.
- **Rating (stars).** 0 to 5. Independent of the flag.
- **Color label.** Red, yellow, green, blue, purple. What each color means is up
  to you.
- **Auto-advance.** After marking a photo, move to the next one automatically.
  In photoRx, Shift + a culling key does it once even when it is off.
- **Loupe.** One photo filling the screen (from a jeweler's magnifier).
- **Compare (two-up).** Two photos side by side, to choose between near-identical
  frames.
- **Badge.** A mark on a grid cell: the **pill** below the photo holds the flag
  and stars; the **color bar** along the cell's bottom edge shows the color label.
- **Highlight** (keyboard focus). The one grid cell the culling keys act on,
  shown with a green ring. Not a selection: selecting several is batch culling.
- **Stack.** The files of one shot shown as one cell: same folder, same base
  name (`DSCF0007.RAF` + `DSCF0007.JPG`). The **cover** is the file shown.
  **Expanding** a stack shows its files as separate cells again.
- **Filter row.** The strip above the grid that narrows what shows: flag and
  color, then (the view row) stars, a keyword and Find. A photo that **no longer matches** after you change it stays until the
  filter is **refreshed** (applied again).
- **Smart collection.** A saved filter: "picked, green label, X100V, 2026". It
  updates itself as decisions change.
- **Hierarchical keyword.** A tag with a path, `places/philly`. Matching
  `places` finds everything under it.
- **Sweep (drag-select).** Selecting by dragging across the grid (D-68):
  the run of photos between where the drag began and where it is, in the
  grid's order. A **marquee** (rubber band, Finder's) selects a
  rectangle instead; photoRx's follows the time line, as Shift-click
  does. On a phone it is Google Photos' **long press and slide**.
  **Edge scrolling** (autoscroll): the grid moving by itself while the
  pointer is near its edge.
- **Find sheet, search, facets.** The sheet the magnifier opens (D-68).
  Its **search** is free text: every **term** must match (an **AND**
  search); a **quoted phrase** matches its words together; a minus makes
  an **exclusion** (`-blur`). Its lists are **facets**, values to filter
  by with a count each (**faceted search**, as shops and Lightroom's
  Library Filter do); each count is worked out with the other choices
  applied but not its own, so choosing a camera narrows the years but
  not the other cameras.
- **Static site, static site generator (SSG).** A website that is only
  files (HTML, CSS, pictures), made ahead of time by a program (Astro,
  Hugo) and served by any web server, with no code running per visit.
  photoRx's site (D-69) is one, as glitchRx's.
- **Demo library, synthetic images.** Pictures made by a program instead
  of a camera (`site/scripts/demo-library.py`: **procedural** landscapes
  from gradients and noise), so screenshots never publish real photos.
  **Fractal noise**: random wiggles added at several scales, each smaller
  and fainter, which is why the ridges look like mountains.
- **Headless browser.** A browser with no window, driven by a script
  (playwright-core here), for tests and screenshots.
- **All photos.** The whole library as one grid (D-39, D-68), at the
  head of the folder list. Search and filters cover what is open, so
  searching everything means opening All photos first, as Lightroom
  searches its current source (a folder, or All Photographs).

- **Fit, 100% (1:1).** Fitted: the whole photo as large as the screen
  allows. 100%: one pixel of the photo on one pixel of the screen, the
  view for judging focus. Zooming past 100% only enlarges pixels.
- **Burst.** Frames shot in quick succession (continuous drive). photoRx
  groups them into one cell, like a stack.
- **Continuous drive, sequence number.** The camera mode that keeps
  shooting while the shutter is held; each frame records its number in
  the run (1, 2, 3...). Fujifilm writes it in its **maker note**, a
  camera maker's private block inside EXIF.
- **Compare, "winner stays".** Two up: the best so far stays on one side
  while the others take turns on the other (Photo Mechanic and Lightroom
  call variations of this compare and survey).

## Files and metadata

- **`.glrx`.** A glitchRx project: a zip holding the original photo, the recipe
  (the layered edit, a "setlist" in glitchRx) and a preview of the result.
- **`.phrx`.** A photoRx project: the same zip as a `.glrx` (the original, the
  steps, a preview), named for the app that made it. Formats that share one
  container this way: `.docx` and `.xlsx` (Office Open XML), `.odt` and
  `.ods` (OpenDocument). The `mimetype` line inside tells them apart: it
  is the zip's first entry, stored uncompressed, so a reader can identify
  the file from its first hundred bytes without unzipping anything. The
  sheet calls it a **Project** (Picture or Project).
- **Source (of an edit).** What the steps run on: the photo itself, or
  for a `.phrx` the original inside it (`media::decode_source`), not its
  preview, which already has the steps in it.
- **Projective transform (`matrix3d`).** A homography drawn by the
  browser: CSS's 4 x 4 `matrix3d` holds a 3 x 3 one with the depth row and
  column left alone. The crop screen draws the moved photo this way (D-58).
- **Ruler dial.** A strip of tick marks that slides under a fixed needle,
  as Photos' straighten control; photoRx's `Ruler` (D-58).
- **Detent.** A felt stop in a dial or knob (a notch); the ruler's catch
  at zero is a soft detent.
- **Mode (of a screen).** One of several views of the same screen, chosen
  with a segmented control: the crop screen's Crop, Straighten and
  Perspective. Not the same as photoRx's cull and edit modes.
- **Manifest.** The small file inside a container that describes the rest:
  `project.toml` in a `.phrx` (format, version, which entry is the
  original, what wrote it).
- **Deterministic output.** The same input gives the same bytes every time;
  a `.phrx` fixes its zip timestamps for this, so saving twice changes
  nothing and backups deduplicate.
- **Step.** One edit in a recipe: a tool, its settings, and optionally a mask
  and an opacity. Steps run in order.
- **Toolbox (a step card's).** The folding section under a step's
  settings that holds its opacity and mask; called Blend until
  2026-12-05. Closed unless opened (a **disclosure**, the chevron its
  **disclosure indicator**), open while the mask is edited.
- **Shelf vs group.** A tool's **group** is the server's (Light, Color,
  Pixel), which decides how the page treats it (photo tools take no
  encoding); its **shelf** is where the add tab shows it. The EQ shelf
  shows Zone EQ, Detail EQ, Hue EQ and Neutrals EQ, whose groups
  stay Light and Color.
- **Mask** (layer mask). Where a step's result shows: white shows it,
  black hides it, grey shows it partly, as a layer mask in Photoshop. In
  photoRx and glitchRx a mask is a list of **parts** (components: brush,
  pen path, brightness range, gradient, radial, rectangle), each
  **added**, **subtracted** or **intersected** with the parts before it,
  each with its own **feather** (a soft edge) and opacity. Stored as
  shapes, not pixels, so it is exact at any size (D-64).
  **Local adjustment** (Lightroom's word): a step with a mask.
- **Rubylith.** The red overlay showing a mask while it is painted, named
  after the red masking film printers cut by hand. The **apple** hides
  it; the **venetian mask** switches a mask (or one part) off and on.
- **Edit mode.** photoRx's editor (Lightroom's "Develop"): the photo, its
  **steps column**, the **tool rail** at the right edge, and the **strip**
  of the folder's photos. **Live preview:** while a slider moves, the
  server renders the unsaved steps on the photo's preview picture.
  **Hold for the original:** press and hold the photo, or hold \.
- **Resizer** (a **splitter**; ARIA's role is `separator`). The steps
  column's left edge on a desktop, dragged to make the panel wider or
  narrower (D-82). Its width is a **per-device setting**, kept in the
  browser's localStorage, not in the data folder.
- **Setlist.** glitchRx's name for the recipe file: TOML, `[[step]]` entries
  (glitchRx calls them jams on screen), each with its effect, the effect's
  version and its settings. photoRx keeps the format and says "edit" and
  "steps" on screen.
- **Bit depth.** How many levels each color channel has: 8 bits is 256, 16
  bits is 65,536. More levels mean smoother gradients after strong edits
  (no banding in skies). A raw file holds 12 to 14 bits from the sensor;
  "more highlight detail" comes from those extra levels above what a JPEG
  keeps, recovered while developing the raw.
- **Depth (of an edit).** The bit depth an edit runs at, written as
  `depth = 16` in a setlist (glitchRx's word). In photoRx the photo decides
  it (D-61): 16 for raws and 16-bit files, 8 for the rest. In code, a
  `Picture` is a raster of either depth (`Picture::Eight`, `Picture::Sixteen`)
  and `Bits` is the trait both engines' sample types meet.
- **White balance: temperature and tint.** Temperature (kelvin) is the
  color of the light along the Planckian locus, the curve of colors a
  glowing body gives off as it heats, orange at 2000 K to blue at 15000 K.
  Tint moves off that curve toward green or magenta (fluorescent light).
  In code the light becomes channel multipliers through the camera's
  color matrix (`rx_raw::wb`). Searches along the curve use mireds
  (1,000,000 / kelvin), the scale on which equal steps look equal.
- **As shot.** The settings the camera recorded. A raw setting left at
  the camera's own is left out of `[develop]`.
- **Gray-point picker** (white balance eyedropper; Phil: "gray point
  picker"). Tap something that should be neutral grey; the white balance
  that makes it so is set.
- **Loupe.** The gray-point picker's round magnifier: crosshairs, a drag
  handle, a check to confirm.
- **Highlights and Shadows (raw).** Move the bright or the dark tones
  on the raw's tone curve, plus brighter and minus darker (-100 to 100
  since developing version 2). Minus Highlights is **highlight
  recovery**: it steepens the curve just below white so detail there
  comes back. Work on the 16-bit data before any step.
- **Developing version.** The number a raw's `[develop]` table carries
  so it renders the same later. An older version is **upgraded** as it
  is read: rewritten in the current version's terms, the picture the
  same (version 1's Highlights ran the other way).
- **Monotonic curve** (never turning back). Brighter in, brighter out.
  A curve that dips would turn a gradient's light end darker than its
  dark end; it is what limits how far one curve can push.
- **Local tone mapping.** Moving shadows and highlights by a blurred,
  edge-aware brightness map rather than by each pixel's own value, so
  the regions move while their detail stays: how Lightroom's sliders go
  further than a single curve can. Zone EQ is photoRx's.
- **Global vs local tone.** A **global** tone tool (Curves, the raw
  curve, Levels) gives every pixel of one value the same new value: it
  can add or remove contrast inside a region (steep or flat), and a
  steep part flattens what is outside it. A **local** one (Zone EQ,
  Detail EQ) moves a pixel by its neighborhood, so a region moves
  as one and keeps its inner contrast; it cannot by itself make a
  region punchier. The two complement each other, so neither replaces
  the other.
- **Split toning / color grading by brightness.** Tinting the shadows
  one way and the highlights another (cool shadows, warm highlights).
  photoRx has it twice: Color balance tints every pixel by its
  brightness band; **Neutrals EQ** tints only the grays, along a curve
  from black to white, leaving colors alone (a tab of Hue EQ until Phil
  made it a step of its own, 2026-12-05).
- **White point and Black point (raw).** The two ends of the tone
  curve: where the brightest tones land and how deep the darkest go.
  Lightroom calls these sliders **Whites** and **Blacks**, which is
  what the raw's file keys stay (`whites`, `blacks`); photoRx labels
  them White point and Black point (Phil, 2026-12-05: "Whites and
  blacks feels wrong"). Strictly, a **Levels** white point stretches
  every tone toward it; these bend only the top or bottom of the curve
  and leave the middle, which is why Lightroom avoided the term. Not to
  be confused with the **white point of a color space** (the color
  counted as white, such as D65), which is white balance's business.
- **Lighting (the step, D-78).** Highlights, shadows, White point and
  Black point as a step for any photo: the raw's four, the same code
  (rx-develop's `tone.rs`). Phil's name: **Tone** reads as sepia, and
  Lightroom's equivalent panel is called **Basic**. Highlights and
  shadows are **tone-range adjustments** (they bend part of a **tone
  curve**); a **global** adjustment like this one changes every pixel
  of the same value the same way, unlike a **local** one (Zone EQ's
  brightness map), which is why there is a limit to how far it can go
  before the curve would turn back (**monotonic**: brighter in, brighter
  out).
- **Raw curve (the raw's tone curve).** Points drawn in the Curves
  editor, opened by the Curve key in the Raw bar, applied last in the
  raw's own tone, before anything is rounded: the Curves step's work,
  done where it has the raw's full precision. Lightroom calls its own
  the Tone Curve.
- **Clipped (sensor).** A channel that reached the sensor's white: its
  true value is unknown. Distinct from clipping on screen (a value past
  display white), which a stop less exposure undoes; a sensor's clip
  cannot be undone, only rebuilt.
- **Rebuilt highlights (highlight reconstruction).** A clipped channel
  estimated from the two that held, using the color measured along the
  clipped area's edge. photoRx's is after darktable's **inpaint
  opposed**, by ratio rather than difference. It helps most where
  green, the channel a white balance amplifies least, clipped first.
- **Show clipped (zebras).** Diagonal stripes over what the sensor
  clipped. "Zebras" is video's name for them.
- **Noise reduction: luminance and color.** Luminance noise is grain;
  color noise is blotches of false color, worst in shadows at high ISO.
  photoRx cleans them apart (the Noise and Color noise sliders).
- **Variance-stabilizing transform.** A square root (Anscombe's, in its
  exact form) that makes a sensor's noise the same size in shadows and
  highlights, so one threshold fits all. Undone afterward.
- **A trous wavelet ("with holes").** Detail split by size with one small
  blur repeated at doubling spacing (the holes): the differences between
  blurs are the detail at 1, 2, 4, 8 and 16 pixels.
- **Soft thresholding.** Each detail value moved toward zero by a fixed
  amount: small (noise) vanishes, large (edges) loses only that amount.
- **Detail key / Detail section.** The Raw bar's third key: the
  sensor's repairs (rebuilt highlights, Show clipped, noise reduction).
- **Plain slider vs tick-mark dial.** The editor's slider
  (`RangeInput`, the Raw bar's `RawSlider`) vs the ruler dial
  (`Ruler`, a strip of ticks under a needle, still on the crop screen).
- **Ratio scale (log scale).** Slider positions spread by ratio, so
  2000 to 3000 K takes as much travel as 10000 to 15000 K. The Raw
  temperature uses it.
- **Raw toolbox.** Phil's name (2026-12-05) for the card left of Canvas
  on raws and the bar it opens (D-62, the "Raw card" and "Raw screen" in
  older notes; the bar was headed "Raw sensor" until then). The raw's
  own settings: white balance, tone, color, sharpening and noise, under
  the aperture icon. Not to be confused with a step card's **Toolbox**
  (opacity and mask).
- **Area average (box filter).** Shrinking a picture by averaging every
  source pixel each output pixel covers: fast and free of aliasing.
  photoRx uses glitchRx's (`Raster::resize`) for the pictures it sends to
  the screen.
- **Decode once, develop often.** The slow half of a raw (reading,
  demosaicing: `Sensor::decode`) is done once and kept in memory; the fast
  half (`Sensor::render`) runs on every slider move. The kept result is a
  cache in memory, never written to disk.
- **Developing a raw.** Turning sensor data into a picture: demosaicing
  (filling in the two colors each sensor pixel did not see), white
  balance, exposure, highlight recovery, a color profile and a tone curve.
  **X-Trans** is Fujifilm's sensor color pattern (6x6 instead of the usual
  2x2 Bayer), which needs its own demosaicing.
- **Mosaic** (CFA, color filter array). The sensor's raw pattern: each
  pixel saw one color through a filter. **Demosaicing** methods differ in
  sharpness and artifacts: **bilinear** (fast, soft), **PPG** (Bayer, fast
  and good), **Markesteijn** (X-Trans, 1 or 3 passes; 3 is cleaner and
  slower). A **maze pattern** is the faint artifact a weaker X-Trans
  method leaves in flat areas.
- **Linear** (scene-referred) color. Values proportional to the light that
  hit the sensor, before any tone curve. White balance and exposure are
  plain multiplications there, which is why they belong to developing.
- **Tone curve** (base curve). The curve that turns linear sensor data
  into a picture that looks natural; without one a raw looks flat.
  **Highlight roll-off** (shoulder): bending the top of that curve so
  bright areas fade into white instead of clipping.
- **Raw DNG and linear DNG.** A raw DNG keeps the mosaic (a RAF or CR2
  rewritten in Adobe's open format, still to be developed). A linear DNG
  holds a finished RGB picture without its tone curve, so another editor
  can keep adjusting it at full precision. photoRx writes a raw DNG for a
  RAF or CR2 nobody has edited, and a linear one for everything else
  (D-63).
- **Active area.** The part of the sensor's data that holds the picture
  (the rest is masked pixels, kept for measuring black). A DNG states its
  color pattern from the active area's corner, not the data's; rawler
  0.8.0's reader got that backwards, which rx-raw corrects.
- **ProfileToneCurve.** A DNG tag giving the tone curve a reader should
  use instead of its own. photoRx's linear DNGs carry a straight one, so
  Lightroom opens them looking as exported. darktable ignores it and
  applies its own.
- **ProRAW.** Apple's raw format on iPhones: a linear DNG (already
  demosaiced and merged from several frames), with the white balance in
  its `AnalogBalance` tag and a local tone map (`ProfileGainTableMap`)
  that photoRx does not apply. The iPhone's "ProRAW Format" setting picks
  the compression: "JPEG Lossless" opens in photoRx, "JPEG-XL Lossless"
  not yet (JPEG XL, the newer image codec, at 10 bits).
- **AnalogBalance.** A DNG tag: gains already applied to each color
  channel before the data was stored; the color matrix is scaled by them.
- **Conversion** (as opposed to an edit). A file rewritten in another
  format with nothing changed, such as a RAF left as it is exported as
  DNG; it keeps the photo's own name, without `-edit`.
- **rawler.** The Rust raw decoder behind dnglab (LGPL-2.1).
- **Exposure.** Brightening or darkening the whole picture as if more or less
  light had reached the sensor, measured in stops (EV): +1 doubles the light.
- **White balance.** Correcting the color cast of the light (warm tungsten,
  cool shade), set as temperature (blue to amber) and tint (green to magenta).
- **Sharpening.** Raising contrast along edges so detail looks crisper; the
  usual method is the **unsharp mask** (subtract a blurred copy).
- **Noise reduction.** Smoothing the grain high ISO leaves, ideally without
  smoothing real detail; it works against sharpening, so the two are set
  together.
- **Straighten.** Rotating a few degrees to level a horizon, cropping the
  corners that turn in.
- **Perspective crop** (perspective correction, keystone correction).
  Pulling a picture's four corners so converging lines (a building shot
  from below) stand straight again.
- **Recipe.** A list of edits replayed on the original, never baked into new
  pixels (non-destructive editing).
- **PSD, PSB.** Photoshop's document format, and its "large document"
  variant for files over 2 GB or 30,000 px. Layers, plus a flattened
  **composite** of them all at the end, which is what photoRx shows.
- **AVIF.** A photo format built on the AV1 video codec; **dav1d** is the
  standard open-source AV1 decoder (from VideoLAN).
- **PackBits.** A simple run-length compression (Apple's, from the 1980s)
  that PSD uses row by row: a count byte, then either literal bytes or one
  byte to repeat.
- **Box downscaling.** Shrinking by averaging each block of pixels into
  one, done while reading so the full-size picture is never held.
- **Project preview.** The finished picture a `.glrx` carries (1024 px).
  photoRx shows a project by it, and reads the capture date from the
  original inside.
- **File kind.** photoRx's name for a file format (`jpeg`, `raf`, `glrx`...),
  from the extension. **File label**: the small tag naming it on a
  thumbnail, switched per kind in Settings.
- **Sort order.** The order of the grid: capture date (oldest or newest
  first) or file name.

- **RAW, RAF.** A RAW file holds the sensor data before processing. RAF is
  Fujifilm's RAW format (`DSCF5390.RAF` in `~/Pictures`).
- **CR2, CR3.** Canon's RAW formats. CR2 (to about 2018, the 6D among them)
  is TIFF-based; CR3 (newer bodies) is built like an MP4 file.
- **TIFF, IFD.** TIFF is a container format many RAWs are built on. Its
  **IFDs** (image file directories) are lists of tagged values, such as where a
  preview image starts and how long it is.
- **Embedded preview (embedded JPEG).** A full or reduced JPEG the camera stores
  inside a RAW file, which shows a RAW photo without decoding it.
- **EXIF.** Metadata the camera writes into the file: date, camera, lens,
  exposure, **orientation** (which way up the photo is).
- **ICC profile.** A description of a photo's color space (sRGB, Display P3,
  Adobe RGB). Browsers use it to show colors correctly: **color management**.
- **APP2 segment.** A block in a JPEG's header; ICC profiles live in one or
  more of them, since a JPEG block holds at most 64 KB. Untagged images are
  read as sRGB.
- **Wide gamut.** Color spaces with more saturated colors than sRGB, such as
  Display P3 (iPhones) and Adobe RGB (some cameras and scanners).
- **XMP.** Adobe's open metadata format, XML. Stored either inside the file
  (JPEG, TIFF, DNG) or next to it in a **sidecar** file.
- **XMP packet.** One block of XMP inside a file, between
  `<?xpacket begin ...?>` and `<?xpacket end ...?>`. Where it lives depends
  on the format: a JPEG's **APP1 segment** (one of the numbered blocks
  before the picture data, each at most 64 KB), a PNG's **`iTXt` chunk**
  (a text chunk; PNG files are a list of named chunks, each with a CRC
  checksum), a TIFF's or DNG's **tag 700**. photoRx writes one into
  exported edits (`xmp.rs`).
- **IFD (Image File Directory).** A TIFF's table of tags: a count, then
  12 bytes per tag (number, type, count, the value or where it is). The
  header points to the first IFD, and each IFD to the next. DNG is TIFF,
  so the same. photoRx adds tag 700 by writing a new copy of the first
  IFD at the end of the file and pointing the header at it.
- **dc:subject, lr:hierarchicalSubject.** The two XMP keyword fields:
  Dublin Core's flat list (`travel`, `dc`), and Lightroom's list with the
  levels (`travel|dc`), which most photo programs read.
- **IPTC.** The older metadata block inside a JPEG or TIFF (from the
  press agencies' standard, 1990s): keywords, caption, byline. XMP carries
  the same fields today; programs often write both. Most of `~/Pictures`
  has IPTC keywords another program wrote.
- **Title, caption, notes.** Title: a short name for the photo
  (`dc:title`). Caption: a sentence or two about it (`dc:description`).
  Notes: photoRx's own private remarks, never exported.
- **Chip (token).** A keyword shown as a small rounded label with an x to
  remove it, typed into a field that suggests existing keywords.
- **Sidecar.** A small `.xmp` file next to a photo carrying its metadata.
  photoRx names them after the whole file name: `DSCF5390.RAF.xmp`.
- **Save as.** The name a download is saved under, typed in Export's
  sheet (0.14.0, D-74). photoRx's default is `photorx-` and the date.
- **Show in folder (reveal).** Opening the file manager with a file
  selected. On Linux it is a D-Bus call, `org.freedesktop.FileManager1`
  `ShowItems`, which Dolphin, Nautilus and Nemo answer. **D-Bus** is the
  desktop's message bus: how programs ask each other for things.
- **XDG user directories.** The desktop's named folders (Downloads,
  Pictures...), listed in `~/.config/user-dirs.dirs` so each can be
  renamed or translated (`XDG_DOWNLOAD_DIR`).
- **Toast (notice).** A short message that appears at the edge of the
  window and leaves by itself; photoRx calls it a notice.
- **Contact sheet.** A page of small prints of many photos in a grid, from
  film days (the negatives laid on paper and contact-printed); now a PDF.
  In photoRx, Export's **Sheet** (0.14.0, D-73).
- **Point (pt).** PDF's unit of length: 1/72 inch (about 0.35 mm). Letter
  is 612 x 792 points, A4 595 x 842.
- **Cross-reference table (xref).** The index at the end of a PDF giving
  each object's byte offset, so a reader can jump to any page without
  reading the whole file. Every offset counts bytes, which is why the
  writer works in bytes, not text.
- **DCTDecode.** The PDF filter for JPEG data: a JPEG goes into a PDF as it
  is, with no re-encoding (DCT, the discrete cosine transform, is how JPEG
  compresses).
- **Standard 14 fonts.** Fonts every PDF reader has (Helvetica, Times,
  Courier and their bold and italic, Symbol, ZapfDingbats), so a PDF can
  use them without embedding them. **WinAnsi** is the one-byte encoding
  they use here: Latin-1 letters only.
- **Places (folder browser).** The folders the in-page folder browser may
  open: home, plus the **allow-list** in `config.toml` (`browse`). An
  allow-list names what is permitted and refuses the rest (the opposite,
  a **deny-list**, names what is refused).
- **IPC (inter-process communication), Tauri capability.** How a page in a
  Tauri window calls the app's Rust side (`window.__TAURI_INTERNALS__.invoke`).
  A **capability** says which window, from which address (a **remote**
  URL, matched as a URLPattern), may call which commands; photoRx's window
  may call one, the folder dialog.
- **Desktop key.** A random secret the desktop app makes at each launch and
  gives to both the server and its own window, so the server can tell the
  person at the computer from a page holding only the token. A request
  carries it in a header (`X-PhotoRx-Desktop`).
- **Initialization script.** JavaScript a web view runs at the start of
  every page it loads, before the page's own; how the app hands its window
  the key.
- **Native dialog (system dialog).** The operating system's own window for
  choosing a file or folder (GTK's on this desktop), as opposed to one
  drawn by the page.
- **Glyph.** One drawn shape in a font, found by its number (glyph id).
  A letter is usually one glyph, but "fi" can be one (a **ligature**) and
  "e" with an accent can be two.
- **Shaping.** Turning text into the glyphs to draw and where each goes:
  which glyph for each letter, ligatures, and **kerning** (pairs moved
  closer or apart, as V tucks under A). photoRx uses **rustybuzz**, a Rust
  port of **HarfBuzz**, the shaper in Firefox, Chrome and most Linux apps.
- **Font embedding / subsetting.** Putting a font inside a PDF so it shows
  the same on any computer; a **subset** carries only the glyphs used
  (a few KB instead of hundreds), its name starting with six letters and
  `+` (`XDFOGB+Outfit-Regular`). photoRx uses the **subsetter** crate.
- **CID font, Identity-H, ToUnicode.** How a PDF uses an embedded TrueType
  font with more than 256 glyphs: the page's text is two bytes per glyph
  (a CID, here the glyph's number, the **Identity-H** encoding), and a
  **ToUnicode** map says which letters each glyph stands for, so text can
  be searched and copied. A **Type0** font wraps the CID font.
- **Static vs variable font.** A **static** font file is one weight and
  style (Outfit-Regular.ttf); a **variable** font holds a range of them
  along axes such as weight (`Outfit[wght].ttf`). The sheet embeds static
  files, which every PDF reader draws the same.
- **OFL (SIL Open Font License).** The license of most open fonts: free to
  use, embed and bundle; a changed version may not keep a **Reserved Font
  Name**. Embedding a subset in a document is not a change in its sense.
- **Paper profile (printer ICC profile).** An ICC profile measured for one
  printer, one paper and one ink set. Converting a photo to it before
  printing makes the print match the screen as closely as that paper can.
  **Soft proofing** shows on screen what that conversion will look like.
- **IPP (Internet Printing Protocol).** How computers and phones send jobs
  to network printers; **AirPrint** and **IPP Everywhere** are driverless
  forms of it. **CUPS** is the Linux print system that speaks it and holds
  printer drivers (Gutenprint for many Epson and Canon photo printers).
- **PPI / DPI.** Pixels per inch in the file (PPI) and ink dots per inch
  the printer lays down (DPI). A 4x6 print at 300 PPI needs a 1800 x 1200
  pixel picture.
- **Mirror tree.** A folder that copies the library's folder structure, holding
  only sidecars. Photoraxia writes sidecars there, never into the library.
- **Manifest.** A CSV or JSON list of photos and their decisions. In
  photoRx's Export sheet it is called a **List** (0.14.0).
- **XMP namespace.** The URI that says whose field a name is:
  `xmp:Rating` is Adobe's standard one, `photorx:Flag` is photoRx's own
  (`https://github.com/philcifone/photorx/xmp/1.0/`). It is a name, not a
  page anyone fetches.
- **rsync `--ignore-existing`.** Copy only files the destination does not
  have yet; nothing already there is replaced (or updated).
- **RFC 4180.** The usual CSV rules: commas between fields, a field with a
  comma, quote or line break in double quotes, a quote inside doubled.
- **Tauri.** A Rust framework for desktop apps that draw their window
  with the system's own web view (WebKitGTK on Linux, WebKit on macOS)
  instead of shipping a browser, as Electron does.
- **Child process.** A program started by another. The desktop app starts
  `photorx serve` as its child and stops it on the way out.
- **`PR_SET_PDEATHSIG`.** A Linux setting a child takes on: "send me this
  signal when my parent dies". The catch: "parent" is the thread that
  started the child, not the whole program, so that thread must live as
  long as the child should.
- **Zombie (`<defunct>`).** A process that has ended but whose parent has
  not yet collected its exit status.
- **Launcher entry (`.desktop` file).** The file in
  `~/.local/share/applications` that puts an app in the desktop's
  application menu, with its name, icon and command.
- **Atomic write (write and rename).** Write a file under a temporary name,
  then rename it over the old one: the rename is one step, so a reader
  sees the old file or the new one, never half of either.

## Look

- **Photo surround.** The background directly around a photo. Kept neutral gray,
  because a colored surround shifts how you see the photo's colors and
  brightness (simultaneous contrast).
- **Stage** (`--stage` in `web/src/app.css`). The code's name for the photo
  surround: the area behind the grid and the loupe.
- **Stage line** (`--stage-line`). The neutral hairline dividing grid cells.
- **Pinch.** Two fingers moving apart (zoom in: bigger thumbnails, fewer
  columns) or together. On the grid it sizes the thumbnails instead of
  zooming the page (CSS `touch-action: pan-x pan-y`).
- **Scroll anchoring.** Keeping the same content at the top of the view when
  the layout above or around it changes size; the grid does it by hand
  when its columns change.
- **Toolbar.** A row of controls. The grid has two on one deck: the
  **filter toolbar** (what is shown: flag, colors) and the **view
  toolbar** (how: sort order, thumbnail size; stars to come).
- **Disclosure row.** A row with a chevron that opens the rows under it
  (Settings > Grid > File labels), so a long list stays out of the way.
- **Working line** (D-80). The moving segment under the top bar while
  photoRx works. Standard name: an **indeterminate progress indicator**
  (it says "busy", not "how far"; a bar that fills is **determinate**).
  The 200 ms before it shows is a **show delay**, the 400 ms it then
  stays a **minimum display time**: together they stop **flicker**.
- **Sharpen-in** (D-80). A soft stand-in sharpening into the real
  picture; the web's name for the stand-in is a **low-quality image
  placeholder** (LQIP), and the swap **progressive loading**.
- **Sheen** (D-80). The light sweeping across a cell still being made.
  The usual names are **shimmer** and **skeleton screen** (gray shapes
  standing in for content).
- **Opening page** (D-80). What the desktop window shows while the
  server starts: a **splash screen**. **SameSite** is a cookie's rule
  for which sites' trips carry it; photoRx's is **Strict** (only trips
  started from its own pages), which is why the desktop app loads the
  library twice from the opening page.
- **Position line.** Phil's "progress bar": a short marker on a faint track
  across the top, showing where you are in the photos shown. Not a
  progress bar in the usual sense (how much is done), nor a scrollbar
  (it does not size to what is in view or take drags).
- **Letterboxing.** The empty bands a photo leaves when it is fit inside a
  square of another shape (`object-fit: contain`). A file label is placed
  inside them, on the photo's own corner, from the thumbnail's shape.
- **Chrome.** Everything on screen that is not the content: bars, buttons, panels.
- **Top bar** (`TopBar.svelte`). The family header: a frosted bar with the
  **name tab** (the dark "photoRx" tab hanging from the top-left corner, its
  inner end one smooth curve up into the top edge). In the family pattern an
  app's main action is a green mirror-image tab on the right; photoRx gets one
  when it has Export.
- **Frosted** (glassmorphism). A translucent background that blurs what is
  behind it (`backdrop-filter`), as iOS bars do.
- **Safe area.** The part of a phone screen not covered by the notch, status
  bar or home indicator (`env(safe-area-inset-*)` in CSS). Matters when the app
  runs from the home screen.

## Architecture

- **Vendored copy.** Source copied from another project into this one
  (`web/src/editor/`, from glitchRx, D-50), with a note of the commit it
  came from and every local change marked (`photoRx:`), so a later
  version can be compared and merged by hand. It is the step before a
  **shared package** both apps depend on.
- **Store.** The object that holds a page's state and the methods that
  change it (glitchRx's `App`, photoRx's `editor/lib/app.svelte.ts`).
  Components call its methods instead of changing state themselves, so
  undo, the preview and saving all go through one place.
- **DTO** (data transfer object). The shape data takes on the wire, as
  opposed to inside the program: `RecipeDto` is a recipe as JSON for the
  page; the server turns it into a core `Recipe` and writes it as TOML.
- **Selection, anchor.** The photos chosen in the grid (D-51), kept as
  ids so a filter or an opened stack does not lose them. The **anchor**
  is the one last chosen: where a Shift click's run starts, and which
  photo a toggling key (a color pressed again) is judged by. A Shift
  click is a **range selection**; Ctrl click is **toggling** one.
- **`defaultPrevented`.** A flag on a browser event saying some handler
  already dealt with it. Escape that closes the editor is marked so, and
  the grid, which hears the same key a moment later, leaves it alone
  (without this it also cleared the selection).
- **Download link.** A finished export held on the server for ten
  minutes under a random 128-bit address; the browser fetches it as an
  ordinary file with a proper name (a `blob:` address would be named
  after its random id on Firefox for iOS). The address is the secret, so
  it needs no token.
- **Share sheet** (Web Share API). The phone's own Save Image / Save to
  Files / AirDrop panel, opened from a page with `navigator.share`.
  Browsers allow it only on a **secure context** (HTTPS or localhost),
  so on the LAN over plain HTTP photoRx opens the **save viewer**
  instead: the picture full screen, press and hold to save it.
- **Polling.** Asking the server again and again how something is going
  (the export pill asks four times a second), rather than holding a
  stream open; it works through every proxy and tunnel.
- **rx-develop.** The crate (Rust library) holding photoRx's own tools,
  written to be shared with glitchRx (D-48, D-55). "Develop" as in
  developing a photo: what a darkroom, or a raw developer, does.
- **Linear light.** Pixel values in proportion to the light itself. A
  stored JPEG value is not: the sRGB curve spends more numbers on the
  shadows, where eyes are keen. Exposure and white balance undo the curve,
  multiply the light, and put the curve back, so +1 stop really doubles it.
- **Lookup table (LUT).** A table of every answer worked out once: with
  8-bit values there are only 256 inputs per channel, so exposure and
  white balance compute 768 numbers and then just look each pixel up.
- **Unsharp mask.** Sharpening by subtracting a blurred copy: the
  picture minus its blur is the fine detail, which is added back
  stronger. The name is from the darkroom, where the mask was a blurred
  film copy.
- **Guided filter.** An edge-preserving smoothing: in each small window
  the picture is fitted as a straight line of itself. Flat grain fits a
  constant and is averaged away; an edge varies far more than grain, so
  it passes through. Built from box averages, so it is fast.
- **Clarity / local contrast.** Contrast between neighboring areas
  rather than across the whole tone range: the picture's detail (it
  minus a blur of it) boosted, mostly in the midtones. Done with a plain
  blur it leaves **halos**, glowing rims along strong edges; done with an
  edge-preserving blur (the guided filter) it does not. Lightroom splits
  it by size into Texture (fine) and Clarity (coarse); darktable calls it
  local contrast. Phil's word: "clarity", "mid tone contrast". photoRx's
  first step for it was Local contrast, one size on a slider; it became
  **Detail EQ** before shipping (below). Its **base layer** is the smooth
  part an edge-aware blur leaves; the **detail layer** is the picture
  minus it. The **fast guided filter** works a base out on a reduced
  copy, so a large reach costs no more than a small one (Zone EQ's map
  uses it).
- **Contrast equalizer / Detail EQ.** Contrast changed by the **size**
  of detail along a curve, large shapes to fine texture: darktable's
  contrast equalizer, photoRx's **Detail EQ** (D-67, Phil's name). Yes,
  it is contrast: local contrast, split by size. The picture is taken
  apart into **levels** (a **multi-scale decomposition**), each twice
  the size of the last, by **edge-avoiding à trous wavelets** (Hanika
  2011): a smoothing whose neighbors weigh by how alike they are, so it
  stops at edges. A **halo** is a glowing or dark rim beside a strong
  edge where a boosted level held some of the edge; a guided filter at
  large reaches leaves a little, these wavelets almost none. The tool's
  shown name is a label and can change any time; its id, `detaileq`,
  is what edits store.
- **Saturation / vibrance / chroma.** **Chroma** is how far a color
  sits from the gray of the same lightness (OKLCh's C); **saturation**
  is colorfulness relative to brightness, and in editors the word means
  "scale every color's chroma alike". **Vibrance** scales muted colors
  more than strong ones and protects **skin tones** (orange hues), so it
  can go further before faces or a red shirt look garish. photoRx's
  Vibrance step holds both (D-67). **Gamut**: the colors a space (sRGB)
  can hold; a color pushed outside is **out of gamut**, and **gamut
  mapping** brings it back, here by easing its chroma rather than
  **clipping** each channel, which shifts hue.
- **Dehaze / dark channel prior.** **Haze** (or **atmospheric
  scattering**) mixes a scene with the **airlight**, the haze's own
  color, more so with distance; how much of the scene gets through is
  the **transmission** (`t`), and the airlight times `1 - t` is the
  **veil**. The **dark channel prior** (He, Sun and Tang, 2009): in a
  clear outdoor photo most patches have a pixel near black in some
  channel, so a lifted **dark channel** (the lowest channel, at its
  lowest over a patch) measures haze. photoRx's **Dehaze** (D-67)
  undoes it; minus adds a veil. **Guided upsampling**: the map's
  smoothing is worked out on a small copy and applied at full size with
  each pixel's own brightness, so edges stay sharp.
- **Region rendering / prefix / reach.** Rendering only a **region**
  (the part on screen, a **patch**) of an edit at full resolution, the
  same pixels as the whole render there. Each tool's **reach** (also its
  **support** or **footprint**) says how far it reads around a pixel:
  **pointwise** (a pixel alone), a **margin** (a filter's radius:
  sharpening, noise, Detail EQ), or **global** (it measures or smooths
  the whole picture). The region grows by each margin, working back from
  the output (a **halo** or **apron** of extra pixels, cut off at the
  end). The steps up to the last global one are rendered whole once and
  cached: the **prefix** (a **memoized** intermediate). Phil's "only
  doing that section".
- **Tone equalizer / Zone EQ.** darktable's tone equalizer: brightness
  changed by **zone** (a band of brightness, in **stops**: each stop
  doubles or halves the light) rather than pixel by pixel, read from a
  **luminance mask**, an edge-aware blur of the brightness, so a region
  moves as one and its texture rides along. Phil named photoRx's step
  **Zone EQ** (D-67) after Ansel Adams' **Zone System**, which divides a
  scene into eleven zones a stop apart, 0 black to X white, and places
  each part of a scene on one by exposure and development. photoRx's
  curve spans 8 stops under white to white, not Adams' numbers. The
  **map** is photoRx's word for the luminance mask; **Size** its reach.
  Phil asked whether Local contrast could be an equalizer too: that one
  is the **contrast equalizer** (darktable's name), detail changed by
  its size, a different axis: built as Detail EQ.
- **Hue curves.** Curves whose horizontal axis is the hue circle, red
  around to red: one shifts each hue, one its saturation, one its
  brightness. darktable's color equalizer and Resolve's Hue vs Hue / Sat
  / Lum are this kind of tool. photoRx's is the **Hue EQ** step
  (`hueeq`, D-67; named Hue curves while it was built, renamed by Phil
  to sit with the other EQs). Its companion **Neutrals EQ**
  (`neutralseq`) runs the same engine along brightness instead of hue. A curve that wraps round, its last point running on to its
  first, is **periodic**; its smoothness comes from **Steffen's
  tangents**, each point's slope set by its two neighbors alone, which
  never overshoot a point. **Chroma weighting**: each change scaled by
  how colorful the pixel is, so grays stay put.
- **Selective Color.** Photoshop's adjustment that adds or removes cyan,
  magenta, yellow and black ink within one color family (Reds, Yellows,
  ..., Whites, Neutrals, Blacks); Relative scales by the ink already
  there, Absolute adds a flat amount. A print-trade model: cyan is
  minus red, magenta minus green, yellow minus blue.
- **OKLab / OKLCh.** A perceptual color space (Bjorn Ottosson, 2020):
  equal steps look equal, and changing lightness keeps the hue. OKLCh is
  the same in lightness, chroma (colorfulness) and hue angle. HSL is
  simpler but not perceptual: its "lightness" treats blue and yellow very
  differently.
- **Vignetting / vignette.** Corners darker than the centre. *Vignetting*
  is what a lens does by accident (Lens corrects it); a *vignette* is the
  same look added on purpose (the Vignette step).
- **Lateral chromatic aberration** ("color fringes"). A lens focusing red
  and blue at slightly different sizes from green, so edges toward the
  corners grow red/cyan or blue/yellow seams. Corrected by scaling the
  red and blue planes about the centre.
- **Barrel / pincushion distortion.** Straight lines bowing out (barrel,
  wide lenses) or in (pincushion, long lenses), more toward the edges.
- **Lens profile.** A lens's corrections across the frame. photoRx reads
  the one the camera stores in the file: Fujifilm's lens params in a RAF,
  a DNG's **opcodes** (OpcodeList3: WarpRectilinear, FixVignetteRadial),
  small instructions the DNG standard says to run on the finished
  picture. **lensfun** is the open database of profiles other apps use;
  photoRx does not.
- **Spot healing / cloning** (Retouch). Covering a blemish with pixels from
  elsewhere: **clone** copies them as they are, **heal** keeps the
  texture but matches the spot's own light and color. photoRx's heal is
  **seamless (Poisson) cloning**: the source plus the smoothest
  correction that meets the surroundings at the spot's edge; in a circle
  that correction has a formula (the **Poisson integral**), so no
  step-by-step solving is needed.
- **Film grain.** Random texture added to look like film. photoRx makes it
  from **seeded noise**: random-looking but repeatable, the same every
  render.
- **Guided upright** (Phil's "perspective by drawn lines"). Straightening
  a photo from lines you draw along edges that should be vertical or
  horizontal. photoRx finds the dials' values by **Nelder-Mead** (the
  downhill simplex): a search that tries points around the best so far
  and needs no derivatives.
- **Homography.** A 3 x 3 matrix that moves every point of a picture
  so straight lines stay straight: what a camera turning on the spot
  does to what it sees. Straighten and Perspective are each one
  (D-56). Perspective correction is also called **keystone correction**,
  after the wedge shape a tilted projector throws.
- **Resampling; bicubic (Catmull-Rom).** After a warp, a result pixel
  falls between the photo's pixels, so its color is worked out from the
  ones around it. Bilinear blends the nearest four (soft); bicubic
  weighs the nearest sixteen along a smooth curve, keeping detail
  sharper. Catmull-Rom is the common bicubic curve that passes exactly
  through the pixels it reads.
- **Patch (zoomed view).** The part of the picture on screen, cut from
  a full-resolution render and laid over the enlarged preview once the
  view holds still, so a zoomed view is sharp without rendering the
  whole photo at full size for every pan (glitchRx D-42).
- **Fill (after straightening).** Enlarging a turned picture just enough
  that its frame holds no empty corners. Lightroom calls keeping the
  frame inside the photo **constrain crop**.
- **Owner (of a step).** `owner = "photorx"` in a setlist marks a step as
  photoRx's tool, so photoRx runs it itself and glitchRx can show it
  locked rather than refuse the file.
- **Scale (of a render).** How big a picture is beside the photo at full
  size. A preview a quarter as wide has scale 0.25, so a 2-pixel sharpen
  radius becomes half a pixel there.
- **Atomic replace.** Writing a new version of a file beside it under a
  temporary name, then renaming it over the old one: a rename is one
  step for the filesystem, so anyone reading the file sees the old one
  whole or the new one whole, never half of each. Replace and Save over
  write this way (D-54).
- **Portal.** Moving a component's markup to the page's `<body>` so it can
  cover the whole screen, out of a panel that would clip it. The add tab
  (EdgeTab) does this.
- **Ghost click.** On touch screens the browser sends a `click` a moment
  after the finger lifts. If the tap already closed what was under the
  finger, that click lands on whatever lies beneath (the photo view's Edit
  key once opened Settings this way). Waiting a moment before closing
  keeps the click on the old layer.
- **`:where()`.** A CSS selector that matches like any other but adds
  nothing to a rule's weight (specificity), used to scope glitchRx's
  control styles to the editor without overpowering its components.
- **Bottom sheet.** A panel that slides up from the bottom of a phone
  screen with a **grabber** (the short bar on top) to drag it between
  heights, as Maps does. The steps panel is one on phones.
- **Shared crate.** A Rust library used by more than one app. photoRx uses
  glitchRx's engine, `glitchrx-core`, as a **git dependency pinned to a
  tag**: Cargo fetches that exact release from GitHub at build time, so
  glitchRx's ongoing work never changes photoRx until its pin is moved
  (D-45, D-48). **`git subtree split`** later moves a folder of one
  repository into a repository of its own, keeping its history.
- **Library.** The photo folder photoraxia reads (`~/Pictures` in development).
- **Data folder.** Everything photoraxia writes: database, cache, sidecars,
  settings. Back up this one folder.
- **Index.** The database's record of what files exist and their EXIF. Rebuilt
  from disk; your **decisions** (flags, labels, tags, notes) are what matter.
- **Scan.** Walking the library to update the index. **Walk** (list files),
  **read headers** (EXIF, fingerprint), **thumbnails**.
- **Fingerprint.** A hash of a file's size plus its first and last 256 KiB. Fast,
  and enough to recognize a file after it is renamed or moved.
- **Content hash.** A hash of the whole file. Slower; used to find duplicates.
- **Reconcile.** Matching the index to the disk after a scan: new, moved,
  missing.
- **Thumbnail tiers.** Two sizes: **grid** (512 px) and **preview** (2048 px).
- **DCT scaling.** JPEG stores 8x8 blocks of frequencies (the **DCT**).
  libjpeg-turbo can decode straight to 1/2, 1/4 or 1/8 size by using fewer of
  them, which makes thumbnails several times faster.
- **Lazy loading** (`loading="lazy"`). The browser fetches an image only when
  it scrolls near the screen, so the server renders thumbnails on demand.
- **`minmax(0, 1fr)`** (CSS grid). A column that may shrink below its
  content's width. A plain `1fr` cannot, which made the phone layout wider
  than the screen in the first build.
- **`KeyboardEvent.code` vs `.key`.** `code` names the physical key
  (`Digit5`), `key` the character it typed (`%` with Shift). The culling keys
  read `code`, so Shift+5 still means 5.
- **Optimistic update.** Showing a change on screen before the server confirms
  it, and undoing it if the save fails. Why culling feels instant.
- **Cull bar** (`CullBar.svelte`, provisional). The strip of flag, star and
  color controls at the bottom of the loupe.
- **Virtualized grid.** A grid that only puts the visible rows in the page, so
  100,000 photos scroll like 100.
- **Cursor pagination.** Asking for "the next 200 after this one" instead of
  "page 37"; stays fast deep into a big folder.
- **SQLite, WAL.** The database is one file. **WAL** (write-ahead log) mode lets
  the server read while it writes.
- **Migration.** Code that upgrades an older database to the current schema.
- **statvfs, ST_RDONLY.** The system call that reports on a mounted
  filesystem, and its flag for "mounted read-only". photoRx checks it at
  startup to see whether the second guard is on.
- **User namespace (`unshare -r`).** A way to get root-like powers, such as
  making mounts, inside a private sandbox without being root. Used to test the
  read-only check against a real read-only mount.
- **inotify.** The Linux kernel's file-change notification. One **watch** per
  folder; the system limit is `fs.inotify.max_user_watches`.
- **Breadth first.** Walking a tree a level at a time: every top-level
  folder, then every folder one level down, and so on. The opposite,
  **depth first**, finishes one branch before starting the next. photoRx's
  scan is breadth first so the top of the tree appears first.
- **Scope** (scan). The part of the library a scan covers: the whole
  library, a folder and everything below it, or one folder's own files.
  The watcher's changes become scopes, so a change rescans only its folder.
- **Write lock.** SQLite lets many connections read at once but only one
  write at a time. Under **WAL** (write-ahead log) the readers carry on
  while the writer writes. The scan holds the lock only while writing a
  batch, never while reading the disk.
- **Busy handler.** What a connection does when another holds the write
  lock: photoRx's tries again every 2 ms (SQLite's own timeout naps up to
  100 ms at a time and oversleeps the short gaps between batches).
- **Exclude / excluded folder** (D-38). A folder left out of the library:
  never read, its photos hidden, their decisions kept. "Exclusion list" is
  the setting that holds them (`excluded`). Include brings one back.
- **Long press / press and hold.** Holding a finger on something for about
  half a second, the touch stand-in for a right click. iOS Safari raises no
  event for it, so photoRx times the hold itself.
- **All photos below.** photoRx's view of every photo in a folder and its
  subfolders, together (Phil: "view all photos in this directory tree").
  Lightroom calls the same idea "show photos in subfolders"; in general it
  is a recursive listing.
- **Streaming (a response).** Sending an answer in pieces that the
  receiver can use as each one arrives, rather than all at the end.
  photoRx streams "All photos below" as **NDJSON** (newline-delimited
  JSON): one complete JSON value per line, so each line can be parsed on
  its own.
- **gzip (Content-Encoding).** Compression the browser undoes by itself
  when the server says the answer is gzipped. Repetitive text like a photo
  list shrinks several times over (14.8 MB to 2.4 MB for 250,000 photos).
- **Range query.** Asking an index for the values between two bounds,
  `path >= 'a/' AND path < 'a0'`, which finds everything under folder `a`
  without reading every row.
- **Mode.** One of photoRx's two halves (D-40): **cull mode** (today's app)
  and **edit mode** (planned). Phil: "cull > photo editor".
- **Project file.** A single file holding an edit: `.glrx` for glitchRx,
  `.phrx` for photoRx. Both keep the **recipe** (the steps), not
  edited pixels.
- **Feature flag.** A setting that hides unfinished work, so it can be
  merged into `main` and released, piece by piece, without anyone seeing
  it until it is ready. How edit mode is planned to grow.
- **Long-lived branch.** A branch kept apart from `main` for weeks or
  months. It drifts as `main` moves on, and merging it back gets harder
  the longer it waits; short branches and a feature flag avoid that.
- **Worktree (git worktree).** A second folder checked out from the same
  repository, on a different branch, with its own files. Two pieces of
  work (say a culling fix and edit mode) can then be open at once, each
  with its own editor, session and dev server, without stashing or
  switching. `git worktree add ../photoraxia-edit BRANCH`.
- **Package (packaging).** The app prepared for a system's installer, so
  people install it with `pacman`, `apt` or `dnf` instead of building it.
  Arch's community packages live in the **AUR** (a `PKGBUILD` script);
  Debian's are `.deb`, Fedora's `.rpm`. A **container image** (Docker,
  Podman) is the usual way to install on a NAS. Planned for later.
- **Static linking.** Building a library (libjpeg-turbo) into the program
  itself rather than loading it from the system at start, so the one file
  runs with nothing else installed. Its opposite is dynamic linking, what
  photoRx does today.
- **Library (switching).** The folder photoRx culls. One at a time; each
  has its own database in the data folder (D-41). **Pinned:** given with
  `--root`, so Settings cannot switch it for that run.
- **config.toml.** photoRx's settings file, in the data folder: the chosen
  library, the libraries it knows, and the settings that follow you. TOML
  is a plain-text format for settings (`key = value`).
- **exec (restart in place).** A Unix call that replaces the running
  program with another, here a fresh copy of itself, keeping the same
  process id. photoRx does this to switch libraries. `/proc/self/exe` is a
  name Linux gives every process for its own program file.
- **Flash of empty content.** A blank or wrong in-between screen while the
  next page loads (Phil: "a flash every time I change the page"). photoRx
  avoids it by keeping the current page up until the next one's data has
  arrived, then swapping both in at once.
- **Lazy loading.** Fetching something only when it is needed: the folder
  tree asks for a folder's subfolders when it is opened.
- **Race condition.** A bug that depends on the order two things happen in,
  such as a page reading the folder tree in the instant before a scan
  finished writing it.
- **Safety-net scan.** The periodic full scan that catches what the watcher
  cannot see. It runs at 20 times the last full scan's length, so it never
  keeps the disks busy more than about 5% of the time.
- **Debounce.** Waiting for a burst of events to go quiet and then acting once.
  Copying 500 photos in triggers one rescan, not 500.
- **Polling.** The page asking the server at an interval whether anything
  changed. The alternative is **push** (WebSocket, server-sent events), where
  the server tells the page. Polling a tiny status is simpler and enough here.
- **Generation counter.** A number the server bumps whenever its data changes.
  Clients compare it with the last one they saw, a cheap "anything new?" check.
- **Decompression bomb.** A small file that claims huge dimensions, to exhaust
  memory when decoded. Guarded by a pixel-count cap.

- **PWA (progressive web app).** A website that can be installed like an app
  (home screen icon, its own window, no browser bars), declared by a **web app
  manifest** (`manifest.webmanifest`). "Installable app" means this.
- **Service worker.** A script a PWA can register to work offline and cache
  files. Browsers allow it only over HTTPS or on localhost, so photoRx over
  plain HTTP has none; it installs and runs fine without.
- **Maskable icon.** An app icon drawn with a safe margin, so Android can crop
  it into a circle, squircle or square without cutting into the artwork.

## Infrastructure

### CI, releases and packages (0.15.0)

- **Security advisory (RustSec).** A published notice that a version of a
  crate has a flaw, with an ID like RUSTSEC-2026-0459 and the version that
  fixes it. **`cargo audit`** checks `Cargo.lock` against the RustSec
  database; part of the gate when installed. A **vulnerability** fails
  it; an **unmaintained** warning (no one looks after the crate any more)
  does not.
- **`rust-version` (MSRV, minimum supported Rust version).** The oldest
  Rust a crate says it builds with, in `Cargo.toml`. Cargo will not pick a
  dependency needing newer; raising it is a deliberate commit (1.89 for
  rusqlite 0.43). Not the same as `rust-toolchain.toml`, the exact Rust
  this repository is checked with.
- **CI** (continuous integration). Checking every push automatically,
  on a machine that is not yours. Here: **GitHub Actions**.
- **Workflow.** One YAML file in `.github/workflows/` saying when to run
  (`on:`) and what (`jobs:`, `steps:`). `check.yml` runs the gate on every
  push; `release.yml` makes a release on every tag.
- **Runner.** The machine a job runs on. **GitHub-hosted** (theirs, free
  for public repositories, thrown away after each run) or **self-hosted**
  (yours; risky for a public repository, since anyone's pull request
  could run code on it).
- **Container** (in a workflow). The job runs inside an image, here
  `archlinux:base-devel`, so it sees Arch's libraries, as the AUR package
  will.
- **Cache** (`actions/cache`). Folders kept between runs (crates, builds,
  npm, the raw fixtures) under a **key**, here the lockfiles' hash: a new
  lockfile, a fresh cache.
- **Artifact** (in GitHub Actions). Files a run keeps for download, here
  a release's files from a test run started by hand. Not the same as a
  claude.ai artifact.
- **Release** (GitHub Release). A page on GitHub for a tag, with files
  attached (**assets**) and notes. Ours: the source tarball, the binaries
  tarball, `SHA256SUMS`.
- **`workflow_dispatch`.** A workflow you can start by hand from the
  Actions tab.
- **`git archive`.** Packs the files of a commit as git has them, nothing
  untracked. With `gzip -n` the bytes are the same every time, so a
  checksum of it holds.
- **Checksum** (`sha256sum`). A fingerprint of a file; the package
  refuses a download whose fingerprint differs from the one it was given.
- **AUR** (Arch User Repository). Arch's shared collection of build
  recipes, one git repository per package at `aur.archlinux.org`. An
  **AUR helper** (`yay`, `paru`) fetches the recipe and builds it on your
  machine. No review before a package appears.
  photoRx is not on it: new-account registration is closed, so
  `~/aur/photorx` is a **local package build folder** that pacman
  installs from, and nothing is ever pushed to the AUR.
- **PKGBUILD.** The recipe: where the source is (`source=`), its
  checksums, and the functions **`prepare()`** (fetch crates and npm, the
  only step allowed the network), **`build()`**, **`check()`** (tests)
  and **`package()`** (copy into place).
- **`.SRCINFO`.** A plain summary of the PKGBUILD the AUR's website reads;
  made with `makepkg --printsrcinfo` and pushed with it.
- **makepkg.** Arch's tool that runs a PKGBUILD and makes the package
  file (`.pkg.tar.zst`) that `pacman -U` installs.
- **Split package.** One PKGBUILD making several packages from one build:
  ours, `photorx` (the server) and `photorx-desktop` (the window).
- **Clean chroot.** A fresh, minimal Arch inside a folder
  (`extra-x86_64-build`, from `devtools`), to prove the PKGBUILD lists
  everything it needs.
- **`-bin` package.** An AUR package that installs prebuilt binaries
  instead of building; later, once the release files have proven
  themselves.
- **Sidecar** (Tauri's `externalBin`). A second program shipped inside
  the app bundle beside the window's own; photoRx's server on a Mac.
- **launchd, LaunchAgent.** macOS's service manager, and a per-user job
  for it (a `.plist` in `~/Library/LaunchAgents`): the Mac counterpart of
  a systemd user unit.
- **Toolchain pin** (`rust-toolchain.toml`). Names the Rust version for
  this folder; rustup fetches and uses it here and in CI, so a newer
  clippy's lints arrive only when we move the pin. **Lint drift** is what
  it prevents: the same code passing one clippy and failing a newer one.
- **Default port.** The port a server takes when not told: photoRx 4242,
  glitchRx 2323 (D-15). Development gives its own (7979, 7878).
- **Keep running** (D-83). The desktop app's switch for the **systemd user
  service** `photorx.service`: a unit run by your own systemd instance
  (`systemctl --user`), not root's, from login; **enable** means start at
  login, `--now` also starts it at once. **Linger** (`loginctl
  enable-linger`) keeps your services running while you are logged out.
- **Open to other devices** (D-83). Listening on every address
  (`0.0.0.0`) instead of **loopback** (`127.0.0.1`, this computer only).
  **Link-local** addresses (169.254.x.x) and **container bridges**
  (`docker0`, `br-...`) are left out of the list; the **default route's**
  interface (where traffic leaves the computer, usually the LAN) comes first.
- **`serve --desktop`.** The desktop app's server mode: secrets from files
  in the data folder, the address from Settings.
- **Per-port cookie** (`photorx_token_4242`). Browsers scope cookies by
  host, not port, so two servers on one computer need different names.
- **Parent-death signal** (`PR_SET_PDEATHSIG`). Linux's "signal me when my
  parent dies"; it is held per thread, and a new thread starts without it,
  which is why photoRx sets it again before restarting itself.
- **App manifest** (Tauri, `build.rs`). Declares the app's own commands so
  each gets an `allow-NAME` permission; pages from a **remote origin** (the
  server's `http://127.0.0.1:4242`) may call only what their capability
  lists.

### Earlier

- **Database backup.** A consistent copy of `photorx.db` taken while the server
  runs (SQLite's `VACUUM INTO`). Protects against a damaged database, not against
  losing the disk: that needs **off-machine** backups (your sanoid/syncoid).
- **Retention.** How many old backups are kept before the oldest is deleted.
- **Roadmap** (`ROADMAP.md`). The order of the work; the spec says what, the
  roadmap says when.

- **Read-only bind mount.** Making a folder appear inside a container, with
  writes refused by the kernel. The second guard on the library.
- **`ReadOnlyPaths=`.** The systemd unit setting that does the same for a
  service on bare metal.
- **Key, deck.** A toggle button drawn as a key you press (it goes down,
  and stays half down while on), and the card the keys stand on. Styles
  and tokens: `~/.claude/patterns/keys.md`.
- **Stamp, slide (drift), hold.** The loupe's feedback for a decision: the
  mark shown softly on the photo; the photo drifting out as the next
  drifts in; the short wait before moving on, so the stamp is seen.
- **Undo stack.** The list of changes, newest last, that undo walks back
  through. Code calls it `undoStack`, because `history` is the browser's.
- **Tap zone, double tap, flick.** A region of the screen that does one
  thing when tapped (the side quarters); two taps within 300 ms; a short,
  quick drag (down 60 px within half a second).
- **Fling.** What a browser calls a flick that should keep scrolling. Chrome
  swallows the next tap to stop a fling, so photoRx's keys act on the
  finger lifting (`pointerup`) rather than on `click`.
- **Effect loop.** A Svelte effect that changes a value it also reads, so
  it re-runs itself until Svelte stops it (`effect_update_depth_exceeded`).
  Fixed in the info panel on 2026-12-01.
- **Raw state** (`$state.raw`). Reactive state that is replaced whole, never
  changed in place, so Svelte does not wrap it in a deep proxy.
- **`<optgroup>`.** The labeled sections inside a dropdown (Flag, Stars,
  Color in the double tap setting).
- **Bind mount.** The same folder made to appear at a second path (Proxmox's
  `mpN:` lines). Each mount can be read-only or writable on its own.
- **Inode; device number.** A file or folder's number within its filesystem,
  and the filesystem's number. Every path to one folder, bind mounts
  included, gives the same pair: the way to tell that two paths are one
  folder.
- **User namespace.** A Linux sandbox where an ordinary user acts as root
  for things like mounts (`unshare --user --map-root-user --mount`); used to
  test bind mounts without sudo.
- **Topic branch.** A short-lived branch for one piece of work
  (`export-skip`), merged into `main` with a merge commit that says what it
  did. Replaced phase branches on 2026-12-01, as glitchRx works.
- **Release; tag.** A numbered version (`0.1.0`) marked in git by an
  annotated tag (`v0.1.0`) on the merge commit that made it.
- **Semantic Versioning (SemVer).** MAJOR.MINOR.PATCH. Before 1.0, a new
  feature raises the middle number and a fix the last.
- **Keep a Changelog.** The format of `CHANGELOG.md`: an Unreleased section
  on top, then one section per version, written for people using the app.
- **Deploy key.** An SSH key that can read one GitHub repository and
  nothing else. One key per repository, so photoRx and glitchRx each need
  their own; an `~/.ssh/config` `Host` alias picks the right one.
- **Personal prod vs. beta server.** Your own always-on copy, which may see
  your files, vs. a separate copy for other people, which must not.
- **Hard link.** A second name for the same file: it takes no space of its
  own. The big test library is 588,000 hard links to a few tiny images.
  ext4 allows 65,000 links to one file.
- **Benchmark** (`just bench`). A repeatable timing run against a fixed
  input, so changes can be compared before and after.
- **Blocking.** A request that cannot be answered until something else
  finishes: today, every request that reads the database waits for a scan.
- **Tool chest** (your word) **= pattern library**: `~/.claude/patterns/`,
  the reusable designs shared between projects (top bar, edge tab, keys).
- **Minification.** The build shrinks CSS and JS; it rewrote `240ms` as
  `.24s`, which is why the loupe reads times with their unit.
- **Export.** photoRx's main action: copying the photo files in view to the
  **export folder** (a setting), outside the library. Later it also writes XMP
  and lists.
- **Action tab.** The green tab at the top bar's right, the name tab's mirror
  image: the app's one main action (Export).
- **Atomic create (`create_new`, `O_EXCL`).** Making a file only if nothing has
  the name, checked and done by the filesystem in one step, so two writers can
  never both take it. Export claims each name this way before copying into it.
- **`copy_file_range`.** The Linux call `std::fs::copy` uses: the kernel copies
  without the data passing through the program, and can clone where the
  filesystem allows.
- **Hard link, copy, clone (reflink).** A hard link is a second name for the same
  file (same filesystem *and* same mount only). A copy duplicates the bytes. A
  clone shares the bytes until one side changes; ZFS 2.2+ does this as **block
  cloning**.
- **PWA (progressive web app).** A website that installs to the home screen and
  opens without browser chrome.
- **Secure context.** A page on HTTPS or localhost. Some browser features
  (service workers, the share sheet) need one.
- **Constant-time comparison.** Checking a token without leaking, through
  timing, how many characters matched.
- **SANE.** Scanner Access Now Easy: Linux's standard layer for talking to
  scanners. **Backends** (`epson2`, `epsonds`, `genesys`) drive each
  scanner; **frontends** (XSane, Simple Scan) are the programs you use.
  `scanimage` is its command line.
- **Zone System.** Ansel Adams's way of describing tones as ten steps (zones
  0 to X, pure black to paper white), used to place and adjust tones in
  black and white.
- **Paper grade.** The contrast of a darkroom print paper, from grade 0
  (soft) to 5 (hard).
- **Rebate.** The unexposed border between and around frames on a film
  strip; the clear film base, used to measure a negative's orange mask.
- **Orthochromatic.** Film blind to red, so reds print dark and skies
  dramatic; **panchromatic** film sees all colors.
- **Default peek** (Phil's "hold the name to see the default"). Holding a
  setting's name shows the picture with that setting at its default while
  the value waits aside, outside the history. The code calls it
  `defaultPeek`; EdgeTab's `peek` is a different thing (the small chevron
  that peeks out at the screen's edge to open the add tab).
- **`.icns`.** Apple's icon file: one file holding the icon at every size,
  each a PNG. **Apple's icon grid:** the tile is 824 px inside a 1024 px
  canvas, so every app's icon has the same margin.
- **File association.** Telling the operating system which app opens a
  file type, so a double click works. On a Mac, Tauri's
  `fileAssociations`; on Linux, a **MIME type**
  (`application/vnd.photorx.project`, described in a shared-mime-info XML
  file) plus `MimeType=` in the app's `.desktop` entry. A **launch file**
  is the file the app was started with; macOS sends it as an
  "open files" event instead of an argument.
- **Loose project** (Phil's "a stray file on the Desktop"). A `.phrx`
  opened from outside the library: edited in a one-off session, never
  added to the grid (D-86).
- **EXIF.** The camera's notes inside a photo file: camera, lens, date,
  exposure, location. Laid out like a small TIFF: **IFDs** (image file
  directories, lists of tagged values) for the camera, the exposure (the
  **EXIF IFD**) and the location (the **GPS IFD**). A **maker note** is
  a camera maker's private part of it. photoRx writes a fresh block into
  picture exports (D-87); **XMP** (D-66) carries the words you wrote.
- **GPS block.** The location part of EXIF: latitude and longitude as
  degrees, minutes and seconds, and the altitude. photoRx's switch for
  it is **Include location**.
