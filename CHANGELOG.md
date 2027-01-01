# Changelog

All notable changes to photoRx. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/): before 1.0, a new feature raises
the middle number and a fix the last. A data folder made by any earlier
version always opens in a later one.

## [Unreleased]

### Fixed

- A RAW and its JPEG, unfolded in the grid, are each labeled with their own format. Both
  said RAF+JPG.

## [0.20.1] - 2026-12-29

### Fixed

- The light in the switches of steps, groups and the canvas is in the middle of its key
  again. In 0.20.0 it sat up in a corner.

### Security

- The Linux desktop app takes the fixed `zbus` and `zvariant` for two advisories of
  today: RUSTSEC-2026-0740 and RUSTSEC-2026-0741.

## [0.20.0] - 2026-12-29

A library in a folder of another one now shares its stars and edits. If you have such
libraries, the first start brings their databases together. It copies each one first, into
its `backups` folder, and changes no photo. An older photoRx will not open the data
folder after that.

### Added

- **A library inside another library.** Make a folder of your main library a library of
  its own, for a smaller place to work. Both have the same flags, stars, keywords and
  edits, and it opens at once, with nothing to index.
- **A page for adding a library,** also at the first start: choose your photography
  folder, leave out the folders you don't want before anything is indexed, and pick those
  inside it that are to be libraries too.
- **A Libraries menu** to switch between them: in the pull-down tab on a phone, behind a
  key in the bar on a computer.
- **Connected drives in the folder picker:** network shares and USB disks show beside
  Home, for a library and for exports, with nothing to set up. To leave them out, turn off
  Connected drives in the desktop app's Settings, or set `hide_drives = true` in
  `config.toml`.
- **A library stays open without its drive.** When a disk is unplugged or a NAS is off,
  photoRx says so, and you can go on sorting. Nothing is marked missing, and it carries on
  by itself once the drive is back. If the library was moved, Find it takes its new place.
- **Remove and forget a library.** Remove only takes it off the list; add the folder again
  and all is as it was. Forget deletes what photoRx knows of it, and first writes
  a file that can restore every star, keyword and edit.

### Changed

- **Renaming a folder on disk is quick to follow.** photoRx used to open every photo in it
  again. Your stars and edits still follow, and now so do excluded folders, Import's
  folder and libraries inside it.
- photoRx starts without a library, or with one it can't find, and asks. It used to stop.
- What was called a scan is called an index.

### Fixed

- A drive that does not answer no longer holds up the whole app.

## [0.19.2] - 2026-12-28

The first start reads every folder once more; after that, starts are quick.

### Changed

- **Scans are quick, and only when there is a reason.** photoRx used to read the whole
  library at every start, and again by the clock. It now looks only into the folders that
  changed: when it starts, when you come back after a while, and when you ask. A library
  of 98,000 folders on a network share takes 14 seconds. A folder you open is
  checked as you open it.
- **The arrows say what is going on.** Tap them for what is being scanned, why and how
  far it is, with Stop; and for a quick scan, a full one, or this folder alone.
- **An import takes you to its new folder,** where the photos show up as they are copied.
- Export in the filter bar is its icon alone, so it no longer wraps to a row of its own.

### Fixed

- Imported photos, and anything else new, no longer wait for a scan of the whole library
  to end before they show. An import goes ahead of any scan.
- A card's count of new photos follows the library, instead of staying as it was when the
  card was opened.
- Each library remembers its own import folder.

## [0.19.1] - 2026-12-28

### Fixed

- **Import can go into any folder of the library, wherever the library is.** Change
  opened your home folder, and a browser had no way from there to a library on another
  disk or a network share. It now shows the library's own folders and nothing else, and
  in the desktop app the folder dialog opens in the library.

## [0.19.0] - 2026-12-28

### Added

- **Import from a camera's card.** photoRx finds a card when you put it in its
  computer, mounts it read-only when you open it, and marks the photos the library
  already has, by their contents. The rest are copied to a folder with a date and a
  name you choose, or to one for each month. Every copy is verified against the card;
  nothing on the card is changed, and nothing in the library is replaced. Eject is
  there too.
- **Canvas**, a third tab on the crop screen: put the finished picture on a canvas with
  a border, in inches or centimeters, by dragging its sides, picking a ratio or typing the
  size. Lock the size and the export is made at just that many inches and dpi, shrunk to
  it but never enlarged. Add shapes and text around the photo or over it.
- **Text**, a new step that writes on the photo: 22 fonts, a color, spacing, alignment,
  and bold, italic, headings and lists by a little Markdown. Drag it on the photo.
- **Shape**, a new step that draws a rectangle or an ellipse on the photo, with a color
  or a gradient and a border.
- One list of layers: the canvas's list shows the text and shapes in the photo too. Drag
  one out of the photo to keep it whole and clean, or into it to have the steps after it
  change it. It stays where it was.
- A size for each export: full size, for the web, or a 4x6, 5x7, 8x10 or any other print
  with its dpi. The picture fits inside that size; nothing is cropped or made larger.
- Tap a text or a shape on the photo and its card comes up; one on the canvas opens in
  the Canvas tab.
- **Letters**, a new mask shape: words as the mask for any step.
- JPEG, PNG and TIFF exports of a picture on a canvas say its dpi, so a print program
  opens them at the right size.
- An aperture key in the filter row shows only the photos you have edited, the ones
  with the aperture badge. Under **All photos** it finds them in the whole
  library.
- **Gray Mix**, a new step that turns a color photo gray and sets how light each
  color comes out: a curve with seven dots, a pipette to drag a color from the
  photo, and keys for colored filters, orthochromatic film and an imitation of
  infrared.
- **Print**, a new step for black and white: the paper's grade, from soft (0) to
  hard (5), and a curve of the eleven zones from black to paper white, whose dots
  go up and down. Its pipette works on the photo: press a part and drag up or
  down to lighten or darken that zone.
- **Toning**, a new step: a color for the shadows and one for the highlights, the
  balance between them, and a white, warm or cream paper. Selenium, Sepia,
  Platinum and Cyanotype are keys that show your photo in each and move the
  sliders for you.
- A color tool below the step that made a photo black and white, where it does
  nothing, has a key for it: **Move above b&w step**. Above, it changes how each
  color comes out in gray.
- A group is a tray its steps sit in, with its opacity and mask at the top. Hold its
  header to select or move all of it, as you hold a step's.
- **B&W**, a group of its own at the top of the tool list.
- **Looks**: 23 ready-made looks, at the end of the tool list, with your photo
  shown in each: retro and film ones, plain everyday ones, nature, night, and
  three in black and white. A look goes in as ordinary steps in a group, so you can
  change any of it, and the group's opacity is its strength. Hold a look to see it
  on the photo without adding it. Looks stack, each with its own strength and
  mask: one on the sky, another on the rest.
- **Save as a look**, on any group of steps, keeps it to put on other photos.
- **A lens on the photo:** hold the zoom key for a round lens at 100%, and drag it over
  the photo.
- **A brush for Retouch's Clone,** for hairs and wires, and a **Size** slider for its
  spots.
- **Color noise,** a slider in the Raw toolbox and in Sharpen and noise.

### Changed

- The Steps heading glows slowly, its icon and its line together, while photoRx works.
- **One mask tool.** Every mask is in **Masks**, above the steps, by name. Several
  steps can use the same one, and one screen makes them all. A mask's color and
  brightness parts can read the photo as it is at the step, or the original. Saved
  edits look as they did.
- **The save format is one setting,** the same on every device and blank until you
  first pick one, so nothing is saved in a format you did not choose.
- New raw edits clean color noise from the start. Raws you have already edited keep
  their look.
- Editing a RAW with a JPEG beside it edits the RAW, and the bottom bar names both.
- The magnifier for small brushes now helps with all fine work by finger, and is on
  unless you switch it off. The pipette uses it too.
- glitchRx projects are shown, but no longer edited here: open them in glitchRx.
- Keys that lose something Undo cannot bring back ask first.
- Straighten is on the crop screen's Crop tab.
- On a desktop, the editor's bottom bar opens across the whole window, its
  chevron at the far left. The photo and the steps move up to make room, and
  dragging the bar's line sets how tall it is.
- **Selecting by touch:** a longer hold starts select mode, and takes that one photo.
  Then hold and slide adds a run of them. No hold starts at the grid's right edge,
  where an iPhone's scroll bar is.
- While the list of steps is edited, Done is in the corner and the trash can beside
  Duplicate.
- A step dragged over the edge of a group waits a moment before it goes in or out.

### Fixed

- On an iPhone, typing no longer zooms the page, and the keyboard no longer covers the
  field you type in.
- The grid's scroll bar is no longer hidden behind the filter rows and the grid's lines.
- A second slide to select no longer unselects what the first one took.

### Known issues

- Linux desktop app: another program on the same computer could stop photoRx
  from noticing that it is already open, so a second window may open instead of
  the first coming forward (RUSTSEC-2026-0724, in a library photoRx uses).
  Photos and edits are not affected. It waits for that library's update.

## [0.18.0] - 2026-12-27

### Added

- Before a new version changes the database, it copies the old one to
  `backups/before-schema-N.db`. If the copy cannot be made, nothing changes.
- A log of what photoRx did and what failed, kept on this computer only. The
  README says where it is and what is in it.
- **The editor's bottom bar opens** to the photo's details, with its title,
  caption, keywords and notes to edit: the chevron, a tap on the bar, or I.
- **The same bar in the grid and the photo view.** It stays open as you move
  from photo to photo, and from the grid into the photo view and back. In the
  grid on a phone, a tap shows a photo's details while it is open, and a
  second tap opens the photo. Holding a photo to start selecting closes it.
  I and K now work in the grid too.
- **Collage, a new step:** cut pieces out of the photo and place copies of them.
  Cut as many as you like with the mask tools, then move, size, turn or flip
  each copy, and drag their tiles to say which lies on top. The original stays
  where it is.
- **Refine, for masks.** Paint or draw roughly, and Refine settles the mask onto
  the photo's own edges. It is beside Feather, for each part of a mask and each
  piece of a Collage.
- The channel keys of Curves and Levels have lights in their colors.
- **Mask views and colors.** Beside the apple: the mask as a color over the
  photo (red, green, blue or yellow), in black and white, or the photo cut out
  on gray.
- **A histogram in the editor:** behind the photo count on a phone, on top of
  the panel on a computer, where a chevron hides it. It follows every change.
  Tap it to switch between colors and brightness. A light at each end shows
  when blacks or highlights are lost; tap it to see where on the photo.
- **Breadcrumbs** under the top bar: every folder on the way to where you are,
  and the open photo. Tap one to go there. They take the place of the back
  arrows, the X in the photo view and the folder's name in the bar.
- **Edited photos show it:** a small lit aperture under the photo in the grid,
  beside its flag and stars, and at the right of the photo view's bottom bar.
- **A pull-down menu on phones.** Pull down the arrow beside photoRx, or tap it,
  for all folders, the theme and Settings. photoRx itself goes to the folders.
- **Channel mixer, a new step in Color:** make each of red, green and blue from
  a mix of all three. Grays stay gray unless you set them free.
- **A magnifier for small brushes,** which shows what your finger covers. Off
  until you switch it on in Settings.

### Changed

- **Raw photos start richer:** deeper, softer blacks, a little more contrast,
  and shadows that keep their color. Raws you have already edited look exactly
  as they did.
- **The add tab has five groups:** Light, Color, EQ, Fix and Effects, with at most
  five tools in each. Its icons are lit, and the open group is pressed in.
- The Raw toolbox and Canvas keys stand on the panel itself, with no cards.
- **The folder list's chevrons are at the left,** and open a folder in place
  without leaving the page. Choosing a folder opens it in the list too.
  The folder you are in is lit, with its parents open.
- **A folder's list of subfolders folds away,** by the chevron at its top, so a
  long one does not push the photos off the screen. Each folder remembers.
- That list's first row now reads "View all folder and subfolder images".
- Excluding a folder is a right click on it, or press and hold on a phone; the
  eye that showed beside its name is gone. On a phone the question slides up
  from the foot of the screen.
- **The folder list can be made wider or narrower:** drag the line between it
  and the photos. Double-click it for the usual width.
- The folder lists lie on the same gray as the grid, and the filter keys have as
  much room below them as above.
- Cards have one kind of corner everywhere, sharper than before: folders, steps,
  settings and export.
- Edit's icon is an aperture.
- On a phone held sideways, the top bar's tabs are the size they are on a
  computer.
- **Straighten and Perspective have plain sliders,** in place of the ruler dials,
  and the photo follows them at once, however slow the connection.
- **Arrow keys step a slider:** point at one and press left or right, with Shift
  for ten at a time. Anywhere else they still go to the next photo.
- The smush line moves as soon as you drag it, with no press and hold, and stays
  in sight when it is dragged past the steps, which scroll all the way.
- **Masks show as you paint them.** A stroke has its hardness, feather and
  opacity from the first touch, erasing takes the color away, and nothing
  jumps when you lift your finger. The brush's ring fades as the brush does.
- **Masks have a screen of their own,** in the steps' place, with room for a
  whole brush under the photo on a phone. Each part has a sign for how it
  joins the others. With the mask hidden, press and hold the photo to see the
  original.
- The keys that add to a mask are icons alone, in one row. Hold one, or hover
  over it, for its name.
- **Paint in and Paint out are set for each mask,** not once for all of a
  step's masks, so one can place the effect and the next keep it away. They
  replace Add and Subtract, which did the same. Saved edits look as they did.
- A mask's points, corners and shapes stop at the photo's edge, so you can
  always reach them again.
- Starting something else (Edit mode, Crop, Raw, Retouch) or folding the step
  finishes the mask you were on, and keeps it.
- Zoomed in, a change shows sooner after you move around the photo: pictures
  no longer needed stop rendering.
- The photo view's info button is gone: the bottom bar has its place. The
  photo now makes room for the details instead of being covered by them.
- On a phone, the editor's bottom bar shows the file's name, format and size.
  The rest is in the opened bar.
- The Canvas keys keep their place while the add tab is out, and dragging
  the steps down puts the tab away before it reaches them.
- **Cropping takes the whole screen on a phone,** as in glitchRx: the top bar
  and the status line step aside, and the photo is larger, most of all in
  Perspective.
- The Crop key has a light, on while the photo is cropped, turned, straightened
  or tilted. A step's on/off switch is a key with a light too.
- Reset in the crop screen undoes a quarter turn too.
- **One step's card is open at a time.** Opening one folds the others and brings
  it to the top, and a photo's steps start folded. The key in the Steps card
  still opens them all.
- **Drag a step onto another to group them.** In Edit mode, hold a row and drag:
  between others to move it, onto one to group the two, into a group or out of
  it. Hold a step's card and it comes up under your finger, ready to drag.
- While you drag the smush line, the steps fold to their headers, so a long list
  is short to pass.
- A mask's on/off switch is a key with a light.
- **Editing is much faster.** Changing a step no longer runs the steps above
  it again, the work is sized to your screen, and Zone EQ and Detail EQ take
  about a third of the time.
- **Zoomed in, a masked step follows its sliders,** and so do steps in a group
  with a mask or an opacity. Each change took about a second.
- **HSL's Lightness is softer:** it moves the midtones most and leaves black and
  white alone. Lighten, in the step, has the old way (Flat). Saved edits keep
  the look they had.
- On a phone, the sharp picture comes a moment after you let go of a slider,
  where it took a few seconds.
- Common tools (HSL, Levels, Exposure and others) no longer explain
  themselves. On a computer, a setting's line still shows when you hover over
  its name.
- A deleted step slips away as the others close its gap.
- The editor's top bar no longer has a key for the original: press and hold
  the photo, or hold `\`.
- Behind an HTTPS proxy, the sign-in cookie is marked Secure, so a browser
  never sends it unencrypted.

### Fixed

- **Export takes the photos you selected.** With several selected on a computer,
  the Export key above the grid took the whole folder.
- In a narrow panel, the add tab's row of tools can be reached with a mouse: rest
  it near the end and the row moves, or turn the wheel.
- The keys above the steps no longer shift as you zoom in.
- The Steps card's keys no longer jump sideways as the list's edit mode opens or
  closes.
- Two steps of the same kind could have the same number after Unsmush. Edits
  saved that way are put right when they open.
- The photo no longer shifts by a fraction of a pixel when the sharp picture
  replaces the quick one.
- A crop with a fixed shape lands on whole pixels. Original could lose a pixel
  at some photo sizes, and a dragged corner could be a pixel off.
- The editor could show a photo's size a pixel off, and crop to it.
- After a turn in the crop screen, Straighten and Perspective could show the
  photo the wrong way up on a slow connection.
- Draw lines, in Perspective, no longer tilts the photo sideways when every line
  is upright, or up and down when every line is level. On a building that leans
  a lot, it skewed the picture.
- The editor's bottom bar and the photo's details give the same file size.
- A long note or caption is no longer cut to one line when you move to
  another photo.
- The photo no longer looks stretched for a moment after a crop, a turn or
  an undo.
- Crop opens on the photo at once. On a raw it opened as an empty square until
  the raw was developed. The moving line shows until the photo is rendered.
- A photo's edit could be lost by tapping Crop, or making a change, in the
  moment before the saved edit had loaded: most likely on a slow connection.
- Other ways an edit could be lost are closed. A save that fails is tried
  again until it gets through, also after you move on. The last change is
  saved if you close the page or switch apps at once. A photo edited in two
  tabs, or on a phone and a computer, is no longer overwritten by the one
  opened first: it says so instead. Undoing a turn no longer removes edits
  made after it.
- A `.phrx` in the library that was saved on another computer opens as saved
  there. photoRx kept showing its own older changes. One outside the library
  no longer drops changes made here after saving it.
- On a slow connection the editor shows the photo's small picture at once,
  rather than nothing until the larger one has downloaded.
- After a long scroll, the photos you stopped at load first. They used to wait
  for every photo passed on the way.
- A right click on the smush line no longer leaves it stuck to the mouse.
- The desktop app opens one window at a time. Closing one of two used to
  stop the server under the other. Starting it again, or double-clicking a
  `.phrx`, now brings the open window forward.
- A photo file that crashes its reader is passed over and logged, and the
  rest still load. It could keep the background pass repeating the same
  photos, or stop new photos from appearing until a restart.
- An error inside one request no longer makes every later one fail.
- A damaged raw or Photoshop file can no longer ask for gigabytes of memory,
  which could close photoRx.

## [0.17.1] - 2026-12-22

### Changed

- **A look with depth**, shared with glitchRx and ScanRx (`rx-ui` 0.2.2):
  bars, windows and cards are raised, fields and tracks are sunk, and every
  button is a key that goes down when pressed. Photos are never shaded; they
  cast a shadow on a neutral gray, a little lighter in dark. Color labels
  glow when on.
- **Scrolling areas are wells:** the folder list, the steps, the Raw toolbox
  and the windows scroll over a darker floor, under a shade from the bars.
- **One folder list** for the library, a folder's subfolders and the folder
  picker: a raised card with grooves between its rows.
- **One head for every window:** X at the left, the green key at the right.
  Settings, Find and a selection's keywords change only on Save or Done; X
  and Escape cancel.
- **Edit mode as glitchRx's:** Done is a green key with a check mark, at the
  top and in the bar at the foot. The Toolbox's heading says what it holds,
  and its line stays put as it opens. A group's panel matches too.
- **The Raw toolbox's header stays at the top**, with the gray point, the
  tone curve and Done, and the settings scroll under it.
- The website has the same look, new screenshots, and code that is readable
  in light mode.

### Fixed

- Opening a folder or a photo on a phone no longer reloads the page, which
  flashed blank first.
- Edit mode's bar fits a phone: Remove ran off the edge on narrow screens.
- A long list no longer squashes Edit mode's header, which left Done
  sticking out below it.
- The position marker under the top bar ends at the green tab, so it still
  shows at the last photo, and the working line passes behind the tab.

### Shared with glitchRx

- glitchRx 0.11.1 took from photoRx 0.17.0: the zoom prefetch (`rx-ui`
  v0.1.0's tiles, pinned as the tag's tarball) and the upgrade of jams
  kept in the browser (`upgrade.ts`, with steps saved with their effect
  version).

## [0.17.0] - 2026-12-19

### Added

- **Tabs that keep their own settings.** In Color balance, HSL, Curves
  and Levels each tab holds its own values, so warm highlights and cool
  shadows are one Color balance, and a red curve and a contrast curve one
  Curves. A dot marks a tab that changes something. In HSL, All is a
  rainbow dot at the start of the color row; select several colors to
  edit them together, and a slider over colors set differently reads
  "mixed" until you move it. Curves draws the other changed curves
  faintly behind the one open. Edits made before keep their picture.
- **Quarter turns.** Turn left and Turn right in the crop screen turn
  the photo a quarter, with the crop, the masks and the spots moved
  along. It shows at once. A smushed edit turns too.
- **Turn while culling:** the Turn key on the photo view's and the
  selection's bars, or `]` and `[`, turns the photo or every photo
  selected; Undo puts it back.
- **scanRx's frames** (`.snrx`) show in the library by their preview,
  labeled SNRX. Edit opens the frame's 16-bit positive; the info panel
  shows the scan and the conversion. A project made from one carries the
  positive. photoRx never writes a `.snrx`.
- **Zoom loads around the view.** After the first zoom, the parts of the
  photo around the screen render in the background, nearest first, so
  panning shows them at once instead of waiting.
- A handle on the film strip hides it and shows it again, remembered on
  the device.
- Shift-click on a selected photo takes it out of the selection.
- `systemctl --user status photorx` shows the version and the library
  served, and systemd knows when the server is ready (`Type=notify`).

### Changed

- **The add tab on the desktop too**, in place of the tool rail: the same
  green tab on the panel's right edge as on a phone. With a mouse it
  comes out when the pointer rests on it and goes back a moment after it
  leaves. It steps aside while cropping or in full view.
- **The Toolbox heading** is always green, with a dot while it holds a
  mask or a lowered opacity, and says what it holds.
- **The bottom bar** shows what glitchRx's does: the photo's size, and on
  wide screens its format, depth, color profile and file size and a raw's
  settings; the render time, exact or approximate; and the version at
  its right end, phones included.
- The working line in Edit follows every render and zoomed patch, and
  the notices step aside while a mask is painted.
- photoRx's engine is now glitchRx 0.11.0's. A setlist with a tabbed step
  is written as version 14; older edits, setlists and projects open as
  they were made.

### Fixed

- Added to an iPhone's home screen, the app no longer starts with its
  top bar blurred: the bar is fixed to the top of the window.
- Zooming into a raw before it had finished developing showed nothing.

### Shared with glitchRx

- glitchRx 0.11.0 took from photoRx: the Toolbox heading, the top bar
  fixed to the window (the iPhone home-screen blur), the bottom bar with
  the version at its right end, the add tab on the desktop with hover
  intent, the version in `systemctl status` (`Type=notify`), and quarter
  turns (its setlist's `[frame] turns`).
- photoRx takes glitchRx 0.11.0's tabs that keep their own settings
  (Color balance, Hue and saturation, Curves, Levels), on glitchrx-core
  `v0.11.0`, and its fix that puts the add tab away while cropping or in
  full view.

### For code using rx-raw

- No changes.

## [0.16.0] - 2026-12-13

### Added

- **Groups of steps.** In Edit mode, select steps and press Group: they
  get one switch, one opacity and one mask, and blend as one. Ungroup
  keeps the steps. Rename a group as you rename a step. The header
  counts the steps selected.
- **Smush.** Press the steps at the top into one picture, so only the
  steps below re-render as you work: sliders below heavy steps such as
  Sharpen and noise, Zone EQ or Detail EQ go from about half a second to
  a few hundredths. Smush from Edit mode's Smush menu, or drag the smush
  line above the cards (a tap opens the same menu). The Smushed card
  lists the steps that went in, and Unsmush brings them back.
- A project of a smushed edit carries the smushed picture. Keep the
  smushed steps, in the save dialog's Project tab, keeps them in the
  project so you can unsmush after reopening it; off, the project is
  one-way and smaller to work with.

### Changed

- The Raw toolbox is fixed while the edit is smushed, as the smushed
  picture holds the raw as developed. Crop, straighten and perspective
  still change.
- A project with a smush is project version 3 and needs photoRx 0.16.0
  to open. Projects without one are written as before.

### Shared with glitchRx

- Groups and smush are glitchRx 0.10.0's, written in its setlist format
  (`[[group]]`, `[smush]` and `smushed.png` in a project).

### For code using rx-raw

- No changes.

## [0.15.3] - 2026-12-12

### Changed

- The editor's export dialog closes with an X, not a check: a check
  reads as save, and closing saves nothing. Settings and the setlist
  dialog keep their check, as their changes apply as they are made.
- photoRx's engine is now glitchRx 0.10.0's. Edits look exactly as they
  did, raws included, and a project saved now still opens in 0.15.2.

### Fixed

- A glitchRx project (`.glrx`) holding an original over 512 MB, such as
  a large TIFF scan, opens in the library. The limit is now glitchRx's
  own, 1 GB.

### Shared with glitchRx

- Released alongside glitchRx 0.10.0, which closes its export dialog
  with the same X and opens TIFFs of up to 200 megapixels.

### For code using rx-raw

- No changes.

## [0.15.2] - 2026-12-09

### Added

- Hold a setting's name in a step's card to see the photo with that
  setting at its default; let go and your value is back. It is a look, not
  a change: nothing goes into undo or the saved edit (D-85).
- Double-click a `.phrx` project in Finder or your Linux file manager and
  it opens in photoRx, in Edit, as a `.glrx` does in glitchRx. It can be
  anywhere: one in your library opens as that photo, one on the Desktop
  or a USB stick opens on its own, without joining the library (D-86).
- Save over now works for any `.phrx` you open, wherever it was made,
  as long as it has not changed on disk since you opened it. Your edits
  replace the steps inside; the original photo in it is kept exactly.
- JPEG, PNG, TIFF and DNG exports now carry the camera, lens, capture
  date and exposure, so other apps see where the picture came from.
- **Include location**, a new switch in Export, for every format: where
  the photo was taken goes out only when it is on. It starts off and is
  remembered on each device (D-87).
- A proper Mac icon (`icon.icns`), drawn on Apple's grid: before, a Mac
  would show photoRx's icon larger than other apps', on a grey plate.

### Changed

- DNG exports and `.phrx` projects no longer keep where the photo was
  taken unless Include location is on. Save over follows the switch too,
  so saving over a project or DNG with it off takes the location out.

### Fixed

- On a short window the tool rail's groups scroll, and the menu still lines
  up with the group you tapped. Before, the lower groups could not be
  reached.
- Holding a step to start Edit mode scrolls it into view, so it is not left
  off screen in a long list.

### Shared with glitchRx

- glitchRx 0.9.0 took up photoRx 0.15.0, and its first Mac build passed
  its gate, golden hashes included. The three fixes above came back from
  it (its D-108 for the peek). Tauri's Mac bundler rejects the category
  Graphics; photoRx's Photography is fine.

## [0.15.1] - 2026-12-07

### Added

- On a Mac, `just mac-app` builds `photoRx.app`, with its server inside,
  and a zip of it to send to another Mac. The JPEG and AVIF libraries are
  built into photoRx there, so the app needs nothing from Homebrew to run
  (`docs/macos.md`).

### Shared with glitchRx

- glitchRx took up 0.15.0 (its D-105 and D-106): port 2323, CI, the AUR
  package, Keep running and Open to other devices, and `just mac-app`.
  What photoRx might take back is in `docs/briefs/glitchrx-0.15-back.md`
  (serde_json's security update first).

### Fixed

- Building photoRx on a Mac no longer fails in its folder watcher
  (`notify`), or in the app's check that the server stops with it.
- Show in folder works on a Mac: Finder opens with the file selected.
- serde_json 1.0.157, for two advisories against the version photoRx
  had (RUSTSEC-2026-0649 and -0650: a stack overflow on deeply nested
  input, and validation skipped for a raw value from a map).
- SQLite 3.54.1 (rusqlite 0.43), for RUSTSEC-2026-0459: a flaw in the
  SQLite photoRx carries inside it. Existing data folders open as before.

### Decided

- On a Mac, the data folder stays `~/.local/share/photorx`, as on Linux
  (D-84).

## [0.15.0] - 2026-12-07

### Added

- Each release on GitHub now comes with a ready-built download for Linux
  (x86_64: `photorx` and the desktop app) beside the source, with
  checksums.
- An Arch Linux package: `packaging/aur/PKGBUILD` builds photoRx and its
  desktop app from the release (`makepkg -si` in that folder), with the
  launcher entry and icons. It goes to the AUR once photoRx has an
  account there.
- In the desktop app, Settings' Other devices starts with two switches.
  **Keep running** lets photoRx serve with its window closed and from
  login (a systemd user service; the window joins it when opened).
  **Open to other devices** lets phones and browsers on your network in,
  and shows the address, a QR code to scan, and the token, with Copy and
  New.
- The desktop app keeps its token from one start to the next, on port
  4242, so a phone stays signed in.
- The Arch package installs the user service, `photorx.service`; it also
  runs without the app: `systemctl --user enable --now photorx`.

### Changed

- Two photoRx servers on one computer (say, the app and one you started
  yourself) no longer sign each other out in the same browser: the sign-in
  cookie is now kept per port. Nobody is signed out by the update.
- photoRx's default port is now **4242** (it was 7979). A server
  started with `--port` is unchanged; one started without it moves, so
  update bookmarks and home screen icons.
- On a desktop, the editor's panel can be made wider or narrower: drag
  its left edge, or double-click it to reset. photoRx remembers the width
  on each device.
- In Edit mode and the Raw toolbox, the room the tool rail leaves now
  goes to the photo, not the panel.
- The green Export and Edit tab's word is in Young Serif.

### Fixed

- The desktop app's server could keep running after the app was closed
  or killed, if the library had been switched while it ran.

### Shared with glitchRx

- glitchRx took 0.14.0's waiting signals (D-80), folders beyond home
  (D-76), the desktop Downloads folder and saved notice (D-74), the rail
  stepping aside in Edit mode and the dimmed dialog backdrop (its D-100 to
  D-102). Its desktop key is a cookie, since its server runs inside the
  app; its Edit mode gives the rail's room to the photo, with a panel
  width set by dragging (its D-103, noted in the roadmap for photoRx).
- glitchRx 0.7.1 took up three fixes from photoRx 0.10.0 in its own
  copies of this code: the pinch zoom fix, the sharp zoomed picture after
  a change that ends where it began, and the shorter step cards with the
  folding Toolbox. It also develops raws with rx-raw and reads version 2
  `[develop]` tables with every new key. Nothing changes in photoRx.

## [0.14.0] - 2026-12-06

### Added

- photoRx shows when it is working: a short green line glides under the
  top bar while a raw develops, a render or a sheet is made, and the
  like; a picture still coming shows softly and sharpens as it arrives;
  thumbnails being made for the first time shimmer; Export's buttons
  show a moving line while they work. Quick actions show nothing.
- The desktop app's window opens at once, its aperture opening while
  photoRx starts, and says why if it cannot start.
- photoRx has its own icon: an aperture, in the app's green and cream,
  on the home screen, in browser tabs and in the desktop app's launcher.
- A **Lighting** step, in Light after Exposure: highlights, shadows,
  white point and black point for any photo, JPEG included, and maskable
  like every step. It is the same math as the Raw toolbox's four, so a
  raw looks the same with either.
- Export's sheet has **What** at the top: Photos (the files, as before),
  XMP, List or Sheet.
  - **XMP** writes each photo's flag, stars, color, title, caption and
    keywords as an `.xmp` sidecar other programs read, into photoRx's
    data folder (`xmp/`, laid out like the library), never beside the
    photos. The sheet gives the `rsync` line that copies them beside the
    photos without replacing any sidecar already there.
  - **List** downloads the photos in view as a CSV or JSON file: path,
    decisions, title, caption, keywords, date, camera, lens and exposure.
  - **Sheet** downloads a contact sheet: a PDF of the photos as the grid
    shows them, with their names, a heading and subheading, and page
    numbers. Letter or A4, portrait or landscape, the margin in mm or
    inches, and as many columns and rows as you like; the size each photo
    comes out is shown as you choose. The heading and subheading each
    take a font from ten built in (Young Serif and Outfit to start, with
    serifs, sans and a typewriter face) or Helvetica, previewed as you
    pick. The fonts travel inside the PDF, so the sheet looks the same on
    any computer, accented letters print, and its text can be searched
    and copied.
  - Notes stay private: they are in none of these.
- Lists and contact sheets have **Save as** at the top of Export: the
  name starts as `photorx-` and today's date, and is yours to change.
- The desktop app saves downloads into a **Downloads folder** you choose
  in Settings (your Downloads folder until then), and says where each one
  went, with **Show in folder**. In a browser, a notice says the download
  started.
- The desktop app for Linux: photoRx in a window of its own, from the
  application launcher. `just install-desktop` builds and installs it for
  your user (`~/.local`), `just uninstall-desktop` removes it. The first
  time, it asks where your photos are. Downloads go to your Downloads
  folder.
- Folders beyond your home folder can be opened when choosing a library
  or an export folder: list them as `browse` in `config.toml`
  (`browse = ["/gamehenge/photography"]`). A phone or browser can then
  choose folders there too; with the token alone it cannot add to the
  list.
- In the desktop app, every folder is chosen with your system's own folder
  dialog, which goes anywhere, and Settings has **Other devices**: the
  folders beyond home that phones and browsers may open, to add to or
  remove from.

### Changed

- Zoomed in, an edit with Vignette or Grain renders only the part on
  screen, so it sharpens sooner.
- On a desktop, the Raw toolbox opens in the step pane instead of under
  the photo, so the photo keeps its full size. Its settings are in four
  cards, Light, Color, Detail and Highlights, each folding to a line
  that says what it changed. Phones are unchanged.
- On a desktop, while steps are being edited or the Raw toolbox is open,
  the panel widens into the tool rail's space instead of leaving it
  empty.
- A name already taken now gets `-2` (then `-3`) everywhere, Save in the
  editor included, which started at `-1`.
- Dialogs dim the page behind them without blurring it: on a phone, the
  blurred top bar above a sheet looked broken.
- The loupe's top bar has plain icons, like the grid's, and no longer
  shows the photo's number (the line under the bar shows where you are).
- Clicking the grid's empty space clears the selection.

- Stacks are only a camera raw and the JPEG saved with it. Other files
  with the same name (a scan's TIF, the PSD made from it, a JPEG of it)
  now each show as a photo of their own.

### Fixed

- Switching to a new library no longer shows a "not found" error while
  it is first scanned.
- A point can be added to the Raw toolbox's curve while it is still
  straight.
- Moving through raws in edit mode costs nothing: a raw shows its preview
  picture and is developed only when you first use a tool on it. The Raw
  toolbox shows a turning aperture while the raw is read.
- The desktop app's opening shows for its full length, timed from when the
  window is drawn.

## [0.13.0] - 2026-12-06

### Added

- Retouch: a step for dust and blemishes. Tap the photo to place a spot
  and photoRx picks a matching source nearby; drag to draw a bigger one,
  drag either circle to move it and its edge to size it. Heal blends the
  source into the spot's own light and color; Clone copies it as it is.
  Each spot has its own feather and opacity. Folding the card or turning
  the step off ends placing spots.
- Lens: a step that corrects distortion, darker corners and color
  fringes (Red / cyan and Blue / yellow). On a Fujifilm raw or a DNG that
  carries one, it applies the correction the camera stored in the file;
  the sliders correct by hand, on top, on any photo. It goes to the top
  of the list.
- Vignette (Light) darkens or lightens the corners of the photo as
  cropped; Grain (Pixel) adds film-like grain, the same in the preview
  and the export, from even to rough and clumped.
- Draw lines: on the crop screen's Perspective mode, draw along two or
  more edges that should be straight up or level, and the turn and tilts
  are set to make them so. The dials still fine-tune after.

## [0.12.0] - 2026-12-06

### Added

- The photoRx site (`site/`): what photoRx is, a tour with screenshots,
  and docs written for people using it: installing, a first cull, every
  key and gesture, finding photos, editing, raws, keywords, export,
  hosting, a glossary and a FAQ, with this changelog as What's new. Built
  as plain files (`just site`), like glitchRx's, whose look it shares. Its
  pictures are placeholders for now.

## [0.11.0] - 2026-12-06

### Added

- Find: the magnifier in the filter row (or the / key) opens a sheet to
  search and narrow the photos open. Type words to find them in file and
  folder names, titles, captions, notes, keywords, cameras and lenses;
  every word must match, "quotes" keep words together, and -word leaves
  one out. Below, tap a file type (RAW for every camera raw), a camera, a
  lens or a year, each with how many photos it holds, or set a date
  range. The grid follows as you type, the key then says what it finds,
  and the address keeps it, so a bookmark or reload does too.
- All photos at the top of the folder list: the whole library in one
  grid, where a search covers everything. A search in a folder that
  finds nothing offers to search all photos instead.
- Select by dragging: on a computer, drag from one photo to another to
  select everything between them (hold Ctrl or Cmd to add to what is
  selected); on a phone, hold a photo and slide. The grid scrolls by
  itself near its top and bottom. Then a flag, stars or a color applies
  to them all, as with any selection.
- Ctrl+A (Cmd+A) selects every photo shown, as does Select all in select
  mode; Shift with the arrow keys grows the selection.

### Changed

- In select mode, holding a photo adds it to the selection instead of
  starting a new one.

## [0.10.0] - 2026-12-05

### Added

- White point and Black point in the Raw sensor settings: where the
  brightest tones land, and how deep the darkest go (down for punch, up for a faded
  look). They work before anything is clipped.
- Noise reduction in the Raw sensor settings (the Detail key): Noise
  for grain, Color noise for color blotches, cleaned on the raw before
  anything else. Measured from each photo, so no camera profiles; most
  visible zoomed in.
- Rebuilt highlights in the Raw sensor settings (the new Detail key):
  where the sensor clipped one or two colors, the color and shape are
  rebuilt from the ones that held, so a blown sky or cloud keeps its
  color and gradient instead of going flat white. Show clipped marks
  what the sensor clipped with stripes.
- A tone curve in the Raw sensor settings: the Curve key opens the same
  curve editor as the Curves step, drawn over the raw's own histogram,
  and the curve works on the raw at full precision.
- Detail EQ, a new step (what other apps call clarity and texture): a
  curve across the size of detail, large shapes at the left and fine
  texture at the right. Up brings that size out, down softens it (skin,
  haze), without the glowing halos along strong edges such tools often
  leave. Midtones only spares the darkest and brightest tones.
- An EQ group in the tool list, for the four curve tools: Zone EQ,
  Detail EQ, Hue EQ and Neutrals EQ.
- Vibrance and Saturation, in the Raw sensor settings and as a new
  Vibrance step for any photo. Vibrance brings out muted colors and
  leaves strong ones and skin tones mostly alone; Saturation moves every
  color alike, down to black and white. Neither changes brightness or
  hue, and a color pushed past what the picture holds is eased back
  rather than clipped.
- Sharpen in the Raw sensor settings, beside noise reduction: brings
  out fine detail on the developed raw, as the Sharpen step does.
- Dehaze, in the Raw sensor settings and as a new step: works out how
  much haze lies over each part of the photo and takes it away, so
  distant hills and skies get their contrast and color back. Minus adds
  haze for a softer, misty look.
- Hue EQ, a new step: change one color at a time. Three curves across
  every hue, in tabs: turn a color toward its neighbors, make it more or
  less colorful, or lighter or darker. Grays, whites and blacks never
  change. Behind each curve the photo's own colors show where they sit,
  and the pipette picks a color on the photo and puts a point on the
  curve right where it is.
- Neutrals EQ, a new step: split toning for the grays. Two curves from
  black to white tint only the grays and near-grays at each brightness,
  warmer or cooler, magenta or green: cool shadows and warm highlights,
  a cast taken out of the whites alone, or a faded green in the blacks.
  Skin, skies and foliage keep their color. The photo's grays show
  behind the curve, and the pipette puts a point at a gray you pick.
- Zone EQ, a new step: brighten or darken the photo zone by zone, from
  deep shadow to white, up to two stops either way, after Ansel Adams'
  Zone System. Each region moves as one, so its texture stays and the
  borders between regions stay sharp. Size sets how large a region is;
  the map key shows the zones on the photo as the step sees them, and
  the pipette puts a point at the zone of a spot you pick.

### Changed

- Zoomed in, the sharp picture follows the sliders as they move, for
  every setting and step that allows it: only the part on screen is
  rendered at full resolution, instead of the whole photo. On a 26 MP
  raw, sharpening and noise reduction went from close to a second per
  look to a few hundredths. Masked steps, Zone EQ, Dehaze and glitch
  steps still render the whole photo, though steps after them do not.
- Step cards are shorter: no Settings heading over a step's settings,
  and its opacity and mask fold away under Toolbox, closed until you
  open it (it opens by itself while you edit the mask). The card's
  header still shows a mask's badge and an opacity under 100%. (glitchRx
  shares these cards and will take the same change.)
- The Raw sensor settings are plain sliders, like every other setting,
  instead of tick-mark dials. Temperature spreads by ratio, so daylight
  sits near the middle.
- The Raw sensor settings are now the Raw toolbox, on the card and in
  the bar it opens. Everything is in one place:
  noise reduction sits with the other sliders, and Rebuild highlights
  and Show clipped under them, with no Detail key to open. The aperture
  key at the top, the card's own icon, closes it, as Done and Escape do, and
  there is no Cancel any more: what you set is always kept when you
  leave. Reset still goes back to the raw as shot, and Undo afterwards
  takes the whole visit back in one step.

- Highlights and Shadows in the Raw sensor now run from -100 to 100, plus
  brighter and minus darker, like White point and Black point. Highlights used to
  run the other way (up pulled the bright tones down): edits made before
  open with the number's sign changed and look exactly as they did. Plus
  Highlights (brighter bright tones) and minus Shadows (deeper dark
  tones) are new.
- On a phone, the Raw sensor settings sit in the bottom sheet, so the
  handle drags them up or down, or out of the way for the photo full
  screen, zoomable.

### Fixed

- The photo view's top bar is the same height as the grid's, with
  smaller keys, and its Edit tab the same size as the grid's.
- Pinch zoom on phones no longer jumps around or refuses to zoom out.
  (The stage's gestures are glitchRx's: the same fix is due there.)
- Hue EQ's pipette read the wrong spot on a cropped photo.
- The sharp, full-resolution picture in a zoomed view no longer stays
  hidden (leaving the view soft) after a change that ends where it began,
  such as a slider let go on its old value. glitchRx has the same code
  and will take the same fix.

## [0.9.0] - 2026-12-05

### Added

- Keywords, a title, a caption and notes for every photo. Open the info
  panel in the photo view (I, or K to go straight to the keywords) and
  type: everything saves as you go. Keywords can have levels
  (`travel/baltimore`) and come as chips with suggestions from the ones
  you already use. In the keyword field, Enter with nothing typed moves to
  the next photo and keeps the cursor (and a phone's keyboard) there, so
  a run of photos can be keyworded one after another. Notes are private:
  they never leave photoRx.
- Keywords already in your files (IPTC, XMP, and darktable or Lightroom
  sidecars) are read in once, the first time 0.9.0 starts. The files are
  never changed.
- Keywords for a selection: select mode's new Keywords action shows the
  keywords on all of the selected photos, and those on only some with
  how many ("3/7"); a tap puts one on all. Each change is one undo step.
- Filter by keyword: the Keyword key in the view row opens the library's
  keywords as a tree, with counts. Choosing one shows photos with it or
  with one under it (`travel` shows `travel/dc` too). The same list
  renames keywords (onto an existing one, a merge) and deletes them.
- Exported edits carry their title, caption and keywords (XMP), in JPEG,
  PNG, TIFF and DNG, for Lightroom, darktable, digiKam and the rest.
  Copies of originals stay byte for byte as they were.

### Changed

- The photo view's keys no longer act while you type in a field.
- A batch change may hold up to 10,000 photos (was 1,000), so a whole
  library view can be selected and flagged at once.

## [0.8.0] - 2026-12-05

### Added

- Masks: a step can show in part of the photo only. Open a step's Blend
  section and start a mask with a brush, a pen path, a brightness range,
  a gradient, a circle or a rectangle; combine parts (add, subtract,
  intersect), feather them, switch them off, and copy or paste them
  between steps. The red overlay shows where the step applies. Masks are
  glitchRx's, made and saved the same way, so an edit's masks open in
  either app. On a turned or tilted photo, the photo shows level and
  uncropped while a mask is edited.
- Opening a photo in edit mode says so: "Opening NAME" over the photo,
  with a line sliding along the top, until the edit's picture arrives
  (for a raw, while it develops). As in glitchRx.

### Changed

- glitchRx 0.7.0's projects and setlists open in photoRx, raws included,
  developed as glitchRx recorded (white balance, exposure, highlights,
  shadows). photoRx's engine is now glitchRx 0.7.0's.

### For code using rx-raw

- No changes. photoRx pins glitchrx-core v0.7.0 without its `raw`
  feature, so there is one rx-raw in the build, photoRx's own.

## [0.7.0] - 2026-12-04

### Added

- Raw photos are edited from the raw itself, not the JPEG the camera
  stored inside: RAF (X-Trans included), CR2 and DNG open in edit mode
  developed from the sensor's data at 16 bits, and every tool works on
  them. The first open of a raw takes a second or two; after that,
  changes show as quickly as on a JPEG.
- 16-bit editing: a raw, or a 16-bit PNG or TIFF, is edited and exported
  at 16 bits. TIFF and PNG exports keep the 16 bits; JPEG, WebP and AVIF
  are 8.
- The Raw card, on raws: the sensor's white balance (temperature and
  tint), exposure, highlights and shadows, in a bar under the photo,
  which stays sharp, zoomable and held for the original. They start at the
  camera's own settings. The pipette brings up a loupe: drag it onto
  something that should be grey and press its check to set the white
  balance from it.
- DNG files are listed and shown, with a DNG label.
- Export as DNG, for another raw editor: a RAF or CR2 left as it is goes
  out as its sensor data, lossless (a DNG as it is); an edit goes out
  finished, as a 16-bit linear DNG. The camera's details and the location
  are kept. A photo left as it is keeps its own name (`DSCF0042.dng`),
  without `-edit`.
- iPhone ProRAW opens in edit mode when saved as "JPEG Lossless" (the
  iPhone's ProRAW Format setting). "JPEG-XL Lossless" is not read yet: it
  shows, but edit mode says so.
- A `.phrx` project can hold a CR2 or DNG photo. Such a project needs
  photoRx 0.7.0 or later; the rest still open in 0.6.

### For code using rx-raw

- New crate, `crates/rx-raw`, shared with glitchRx (D-48, D-60): RAF,
  CR2 and DNG decoded and developed into 16-bit sRGB (`probe`, `preview`,
  `Sensor::decode`, `Sensor::render`, `develop`, `Develop`). See its
  README.
- `Develop::shadows`, lifting the dark tones.
- White balance as temperature and tint (`Develop::temperature`,
  `Develop::tint`), the camera's own read back as the same
  (`Sensor::as_shot_white`), and a gray-point picker
  (`Sensor::neutral_at`).
- `dng::from_raw` (a raw rewritten as a raw DNG) and `dng::linear` (a
  finished 16-bit picture as a linear DNG, with the source raw's
  metadata). A linear DNG rx-raw wrote develops with no look, as it went
  in.
- DNGs made from X-Trans RAFs (by rx-raw, dnglab or Adobe) develop with
  the right colors: rawler 0.8.0 misplaced their color pattern.
- A DNG's `AnalogBalance` is applied to its color matrix (iPhone ProRAW
  keeps its white balance there; rawler 0.8.0 leaves it out).
- A DNG compressed as JPEG XL at a depth other than 8 or 16 bits is
  refused with an error (rawler 0.8.0 misreads it), and a panic inside
  rawler is returned as an error rather than unwinding into the caller.

### Changed

- Moving a slider updates the picture faster: while settings change, the
  preview is sent at the size of the screen (a quarter of the data on a
  high-density screen), as glitchRx does, and the sharp version follows
  125 ms after a change stops (was 400).
- After a change, the picture turns sharp about two to three times
  sooner on large and high-density screens (the full-resolution version
  that replaces the preview): 150 ms instead of 400 for a 20 MP raw,
  300 instead of 830 for a 24 MP JPEG.

- A `.phrx` project keeps the original photo exactly as it was, its
  location included. Until now the location was removed, as glitchRx does.

## [0.6.0] - 2026-12-04

### Added

- Select mode on a phone. A tap opens a photo; a long press starts
  selecting, and taps then add or remove photos. A bar along the bottom
  views, edits or exports just the selected photos, and its flag, star and
  color keys set all of them at once. Deselect the last photo, or tap
  Done, to leave; the filter rows dim meanwhile. Selected photos wear a
  light gray outline, or their color label once they have one. Back from a photo, the
  grid starts fresh. Mouse selection on a computer is unchanged.

- **Edit mode** (in progress, 0.6.0): the green tab, now **Edit** (or E,
  in the grid and the photo view), opens the photo in glitchRx's editor:
  the steps beside the photo, the tools on the rail at the right (on a
  phone, the add tab at the edge and the steps in a sheet you drag up or
  down). Levels with its histogram, curves with channel tabs, HSL by color,
  color balance, and invert in seven ways (negative, linear, value, hue,
  saturation, lightness, solarize); every step has an opacity and an
  on/off switch. Hold a step to rearrange the list: select several, drag
  to reorder, rename, duplicate or remove. Hold the photo (or \, or the
  compare key in the top bar) to see the original; undo and redo in the
  top bar. The arrows at the ends of the strip move to the next photo.
  Edits are kept in photoRx's data folder, never in your photos, and the
  grid shows the edited picture.
- **photoRx's own tools in edit mode**: **Exposure** in stops,
  **White balance** (temperature and tint), and **Sharpen and noise**,
  which smooths grain while keeping edges and brings out fine detail.
  The tools are grouped on the rail as Light, Color and Pixel. Sharpening
  is set in the photo's own pixels, so the preview shows what the export
  will look like at that size; zoom in to judge it.
- **Straighten** and **Perspective** on the crop screen: turn the photo
  to level a horizon, and tilt it up, down or sideways to stand up walls
  that lean. The photo is enlarged just enough to leave no empty corners,
  so it keeps its shape and size. They belong to the crop, not the step
  list, and apply to the finished picture.
- **Crop**, the button in the Canvas card above the steps, as in
  glitchRx (lit while the photo is cropped): glitchRx's crop screen, which
  takes the whole screen, a frame over the whole edited photo with thirds lines, Free, Original, 1:1, 5:4 and 16:9
  (turned with the portrait switch), Reset, and Crop or Enter to apply,
  undoable. Moving the frame never changes the steps.
- **The crop screen has three modes**, as in Photos: Crop, Straighten and
  Perspective. Straighten turns the photo with a ruler dial (a gentle stop
  at zero, a finer grid while you turn) and answers at once; Perspective
  has two dials, vertical and horizontal. Both show the whole turned
  photo, with what the turn cuts away dimmed around the frame. Crop applies it all as
  one undo step, and Cancel puts it all back.
- **Zoom** in edit mode, as in glitchRx: the zoom button beside crop, Z,
  a double tap, or pinch (ctrl + wheel and a trackpad pinch too), up to
  800%. Zoomed in, drag or scroll to pan; what is on screen sharpens to
  the full-resolution edit a moment after you stop. A tap on the photo
  hides the panels and brings them back; hold it for the original.
  A tightly cropped photo sharpens the same way once you stop changing
  it.
- **Projects** (`.phrx`): Export's new Picture or Project switch saves
  the edit as one file holding the original photo (JPEG, PNG, TIFF or
  RAF), every step and a preview, to download or save in a folder. Where
  the photo was taken is left out; nothing else in it changes. The same
  container as glitchRx's `.glrx`. A `.phrx` in the library shows with a
  PHRX label; Edit opens it with its steps, on the original inside, and
  Save over writes your changes back into it (only into a project
  photoRx saved, unchanged since). Pictures exported from a project take
  its name; projects never fold into a stack or burst with them, so the
  project and its picture sit side by side.
- **Selecting photos in the grid**: a tap selects a photo (a green ring)
  and more taps select more; a tap on a selected photo opens it. With a
  mouse, a click selects, Ctrl click adds or removes one, Shift click adds
  a run, and a double click opens. The arrow keys move the selection.
  "N selected · Clear" in the filter row, or Escape, deselects. Flag,
  star and color keys decide every selected photo at once, and one undo
  takes it back. Edit works on the selection, and stays off with nothing
  selected; with several selected it opens them as a strip, to edit one
  by one.
- **Export an edit**: in edit mode the green tab opens glitchRx's Export
  sheet. Download the edited photo at full size as TIFF, PNG, JPEG, WebP
  or AVIF, or save it into the export folder (or another you choose),
  with its setlist beside it if you like. A pill over the photo shows
  how far it has got, with Cancel. On a phone, tap Save when it is ready
  for the share sheet, or the viewer where you press and hold to save to
  Photos. **Save over** at the top of the sheet saves the photo's last
  export again with the current steps, and a taken name offers Replace,
  but only for files photoRx exported itself and that nobody has changed
  since; your photos and other files are never written over.
  Setlists can be downloaded, and loaded onto another photo.
- **The sign-in page's heading** is set in Young Serif, as in the app.
- **The photo view's Edit key** is now the green tab at the top right, as
  in the top bar. Edit's icon is a pencil with sparkles.

### Changed

- **Export moved** from the green tab to the right end of the filter
  rows, where it exports what the filter shows, as before.
- **The database moves to version 5** (edits). photoRx 0.5 cannot open
  it afterward; the daily backups can.

### Fixed

- An edit photoRx cannot read (a setting it does not know) is no longer
  replaced by the first change made to it: edit mode says so, shows Not
  saved, and leaves the stored edit alone. Its thumbnail shows the photo
  instead of a broken image.

## [0.5.0] - 2026-12-03

The culling toolkit: zoom, stacks, compare and bursts, for choosing the
best of many near-identical frames.

### Added

- **Zoom** in the photo view: Z for 100% where the cursor is, and Z or
  Escape to go back; pinch on a phone or tablet, or pinch the trackpad.
  Drag to look around. 100% means every pixel of the photo on the screen,
  so focus can be checked; a chip at the top says how far in you are, and
  tapping it goes back. The full-size picture loads on the first zoom (for
  a RAW, the large JPEG inside it).
- **Stacks:** a RAW and its JPEG (or any files of one shot with the same
  name) show as one photo, with its formats in the corner (`JPG+RAF`). Flags, stars and colors go to every file at once,
  and undo puts each back. Tap the formats to see the files one by one,
  and again to fold them back. Export takes all of them. Settings > Grid >
  Stacks turns it off.
- **Compare,** to choose the best of near-identical frames: C in the photo
  view (or the two-column key at its top) shows that photo and the next
  side by side. Keep one with the arrow keys or the Keep keys, and the
  next frame takes the other side, until one is left. Both sides zoom and
  move together, so focus can be judged on the same spot. Flags, stars
  and colors go to the side with the ring; tap the other side, or press
  Tab, to switch. On a phone held upright the two are one above the other.
- **Bursts:** frames shot in a quick run show as one photo, labeled
  with how many (`×4`); tap it to compare its frames and keep the
  best, which then shows on top. Fujifilm cameras mark their bursts, and
  photoRx follows them exactly; for other cameras, shots a second or less
  apart count. The label opens a burst into its frames. Settings > Grid >
  Bursts turns it off.

### Changed

- **The database moves to version 4** (a burst number for each photo). On
  the first start, photoRx reads Fujifilm photos' headers again in the
  background, as on a first scan. photoRx 0.4 cannot open the database
  afterward; the daily backups can.

## [0.4.0] - 2026-12-01

Quick culling wins: filter by rejects and stars, sort, resize the grid,
see where you are, and AVIF, Photoshop and glitchRx files in the library.

### Added

- **Rejects in the filter,** beside All, Picks and Unflagged, to look over
  what was rejected. The flag choices are icons now, as on the cull bar (a
  flag for Picks, a slashed flag for Rejects, a slashed circle for
  Unflagged), so the filter fits one row on a phone.
- **Filter by stars:** five star keys in the second toolbar; tap the third
  to see photos with three stars or more, tap it again for all of them.
  Combines with the flag and color filters, and is kept in the address.
- **Sort order:** a key in the second toolbar says Oldest or Newest; tap
  it to flip the order of capture dates. It follows you between devices.
- **Thumbnail size:** pinch the grid on a phone or tablet (2 to 6
  columns on a phone), or use the slider at the right end of the filter
  row's second toolbar on a computer; double click it for the usual size. Each device
  remembers its own, and the photos in view stay in view as the size
  changes.
- **The position line:** a short green marker along a faint line at the
  top of the grid shows where you are between the first and last photo
  shown; in the photo view it sits under the bar with the name and shows
  the open photo.
- **AVIF and Photoshop files** (`.psd`, `.psb`) in the library. A
  Photoshop file shows its flattened picture, read without opening the
  layers, so even a 550 MB file makes a thumbnail in about a second.
  Building photoRx now needs dav1d (see the README's requirements);
  on Arch, `sudo pacman -S dav1d` before updating.
- **File labels** on thumbnails: a small tag in the photo's top right
  saying its format. Settings > Grid > File labels opens a switch for each
  format; GLRX is on to start, the rest off.

- **glitchRx projects (`.glrx`) in the library** show in the grid and the
  photo view as their finished, glitched picture, sorted by the original
  photo's capture date, and cull like any photo. The photo view's details
  say GLRX, with the original's camera and size, and so does a label on
  the thumbnail. The picture inside is glitchRx's preview, 1024 px on its
  longer side.

## [0.3.0] - 2026-12-01

More than one library: choose, switch and delete them in Settings.

### Added

- **Choose the library in Settings,** as in glitchRx, and switch back to
  any library photoRx has opened before. Each library keeps its own flags,
  stars, labels and excluded folders; the other settings, the thumbnail
  cache and the export folder are shared. Switching restarts photoRx in a
  moment. Started with `--root`, the library is fixed for that run, and
  Settings says so; without it, photoRx opens the library chosen last, so
  `--root` is needed only the first time.
- **Delete a library** from photoRx, from its row in Settings: its
  database and backups go (its flags, stars, labels and excluded folders),
  never its photos. It asks first, and works for libraries whose folder is
  gone too.

### Changed

- **Settings that follow you** (auto-advance, double tap, backups, the
  export folder) are now kept in `config.toml` in the data folder, moved
  there from the database on the first start. Data folders from 0.2 open
  as they are.
- **A shorter top bar,** 44 px, with its tabs reaching 4 px below it (it
  was 52 px), to match glitchRx and the family's sites.

## [0.2.0] - 2026-12-01

Big libraries: photoRx stays quick and usable on hundreds of thousands of
photos, folders can be left out, and a folder can be viewed with
everything below it.

### Added

- **Exclude folders from the library:** the eye on a folder's row in the
  folder list (or a right click, or press and hold on a phone) leaves that
  folder out. photoRx stops reading it and hides its photos, keeping their
  flags, stars and labels; Settings lists excluded folders to include them
  again. Useful for other apps' libraries and caches, or an export folder
  inside the library you would rather not see.
- **View all pictures in a folder,** its subfolders included: the first
  row of a folder's subfolders opens one grid of every photo in it and
  below it, by capture date, ready to cull and filter like any folder. The
  photo view says which folder each one is from. A quarter of a million
  photos open in about a second.

### Changed

- **Big libraries stay usable while they are scanned.** photoRx answers
  from its first second, however large the library: the folder tree shows
  within a moment and fills in from the top as the first scan goes, and
  culling, browsing and saving never wait on a scan. Tested on a library of
  168,000 folders and 588,000 photos. Before, photoRx answered nothing
  until the scan ended, which on a large library on a NAS took half an
  hour, and again at every rescan.
- **Changes show up in about two seconds,** and only the folders that
  changed are read again. The full safety-net rescan runs less often on a
  big library (up to once a day) and no longer interrupts anything.
- **The folder tree loads as you open it,** a level at a time, instead of
  all at once.
- **No blank page between folders:** the folder you are in stays on screen
  until the next one is ready, and thumbnails fade in as they arrive.
- **Exports show up in the library** when the export folder is inside it:
  each exported copy is a photo of its own, with its own flags, stars and
  label, so the same photo can be culled one way in one project and
  another way in another. 0.1.0 left the export folder out of the grid.
  Any folder can be the export folder now, except photoRx's data folder.

## [0.1.0] - 2026-12-01

First release: cull a photo library from any browser, without ever changing
it.

### Added

- **Browse the library as it is on disk.** No import: the folder tree, a
  grid ordered by capture date, and a full-screen view with the photo's
  details (camera, exposure, file). JPEG, PNG, WebP, TIFF, and the previews
  inside Fujifilm RAF and Canon CR2 files. Thumbnails keep each photo's
  color profile. The library is watched, so new, moved and deleted photos
  show up on their own; moved photos keep their decisions.
- **Culling:** pick or reject, one to five stars, and a color label, from
  the keyboard (P, X, U, 1 to 5, 6 to 9), the keys under the photo, or the
  grid with a highlight moved by the arrow keys. Auto-advance moves on after
  each decision; Shift moves on once. Each decision shows as a soft stamp on
  the photo.
- **Phone gestures:** tap the left or right quarter of the photo to go back
  or on, double tap to pick (or to set the action of your choice in
  Settings), flick down to reject, swipe to move.
- **Undo,** as a key and with Ctrl+Z: it puts the last photo changed back as
  it was and goes back to it.
- **Filter** the grid by flag and color label. Photos you change so they no
  longer match stay in view, marked, until you refresh.
- **Export** the photos in view, with their sidecars, into a folder you
  choose in Settings. Nothing is ever overwritten: a file already there is
  skipped, a different one with the same name is saved as `name-2.ext`. The
  export folder may be inside the library (new, or without photos); photoRx
  leaves it out of the grid, even when it reaches it through another mount.
- **Settings,** kept on the server so they follow you between devices:
  auto-advance, double tap, the export folder, daily database backups.
  Light and dark themes for each device.
- **Daily database backups,** the newest 14 kept; `photorx backup` makes one
  by hand.
- **Access from any device** on your network or VPN, with a token; installs
  to a phone's home screen as an app.

[Unreleased]: https://github.com/philcifone/photorx/compare/v0.20.1...HEAD
[0.20.1]: https://github.com/philcifone/photorx/compare/v0.20.0...v0.20.1
[0.20.0]: https://github.com/philcifone/photorx/compare/v0.19.2...v0.20.0
[0.19.2]: https://github.com/philcifone/photorx/compare/v0.19.1...v0.19.2
[0.19.1]: https://github.com/philcifone/photorx/compare/v0.19.0...v0.19.1
[0.19.0]: https://github.com/philcifone/photorx/compare/v0.18.0...v0.19.0
[0.18.0]: https://github.com/philcifone/photorx/compare/v0.17.1...v0.18.0
[0.17.1]: https://github.com/philcifone/photorx/compare/v0.17.0...v0.17.1
[0.17.0]: https://github.com/philcifone/photorx/compare/v0.16.0...v0.17.0
[0.16.0]: https://github.com/philcifone/photorx/compare/v0.15.3...v0.16.0
[0.15.3]: https://github.com/philcifone/photorx/compare/v0.15.2...v0.15.3
[0.15.2]: https://github.com/philcifone/photorx/compare/v0.15.1...v0.15.2
[0.15.1]: https://github.com/philcifone/photorx/compare/v0.15.0...v0.15.1
[0.15.0]: https://github.com/philcifone/photorx/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/philcifone/photorx/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/philcifone/photorx/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/philcifone/photorx/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/philcifone/photorx/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/philcifone/photorx/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/philcifone/photorx/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/philcifone/photorx/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/philcifone/photorx/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/philcifone/photorx/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/philcifone/photorx/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/philcifone/photorx/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/philcifone/photorx/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/philcifone/photorx/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/philcifone/photorx/releases/tag/v0.1.0
