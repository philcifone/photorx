<!-- The app shell (phase 0): a top bar, the folder tree, and the grid of the
     chosen folder; the loupe opens over everything.

     The address bar holds the place (#/f/<folder>/p/<photo>?<filter>), so a reload
     or the phone's back gesture does the expected thing: opening a photo
     adds a history entry, moving between photos replaces it, so Back
     returns to the grid rather than stepping through every photo seen. -->
<script lang="ts">
  import { onMount, tick, untrack } from 'svelte';
  import {
    getBelow,
    getFolder,
    thumbUrl,
    getRootFolder,
    streamBelow,
    getSettings,
    getPhoto,
    getPhotos,
    cameBack,
    getStatus,
    lookInto,
    rescan,
    stopScan,
    type LastScan,
    type Renamed,
    type Away,
    type Restoring,
    type Scan,
    makeDupe,
    removeDupe,
    updatePhoto,
    updatePhotos,
    keywordPhotos,
    searchPhotos,
    updateSettings,
    openProject,
    type Decision,
    type DecisionPatch,
    type Folder,
    type Level,
    type Order,
    type Photo,
    type Settings,
  } from './lib/api';
  import { launchFile } from './lib/desktop';
  import { byName } from './lib/tree';
  import { crumbsFor } from './lib/crumbs';
  import { keyAction, stampFor } from './lib/cull';
  import { remember, type UndoStep } from './lib/undo';
  import { restoreEdit, turnSaved } from './lib/cullturn';
  import { editable, leftOut, whyNot } from './lib/theirs';
  import type { SavedEdit } from './editor/lib/api';
  import { app as editStore } from './editor/lib/app.svelte';
  import { anyUnsaved, settled } from './editor/lib/saves';
  import { stack, type Stack, editFile, rawFirst } from './lib/stack';
  import { burst, type Burst } from './lib/burst';
  import { burstView, dupesView, stackView } from './lib/group';
  import { moveCursor } from './lib/gridnav';
  import { choose, type Choose, keepShown, sweep } from './lib/select';
  import { strip } from './lib/strip.svelte';
  import { keyOf, marked, photosOf, shared, takenOff, type Cell, type Entry, type Kept, type Marks } from './lib/strip';
  import { leavesOf } from './lib/book';
  import { gridSize, setCell } from './lib/gridsize.svelte';
  import {
    fromQuery,
    isActive,
    matches,
    mismatch,
    NO_FILTER,
    toQuery,
    type Filter,
    type Judge,
  } from './lib/filter';
  import FilterBar from './components/FilterBar.svelte';
  import FolderTree from './components/FolderTree.svelte';
  import Grid from './components/Grid.svelte';
  import InfoBar from './components/InfoBar.svelte';
  import Loupe from './components/Loupe.svelte';
  import CardView from './components/CardView.svelte';
  import Compare from './components/Compare.svelte';
  import ContextMenu, { type MenuItem } from './components/ContextMenu.svelte';
  import ImportDialog from './components/ImportDialog.svelte';
  import { importing } from './lib/import.svelte';
  import { waits } from './lib/waits.svelte';
  import { work } from './lib/work.svelte';
  import Editor from './components/Editor.svelte';
  import EditKeys from './editor/components/EditKeys.svelte';
  import { app as editApp } from './editor/lib/app.svelte';
  import Subfolders from './components/Subfolders.svelte';
  import TopBar from './components/TopBar.svelte';
  import CullStrip from './components/CullStrip.svelte';
  import type { Way } from './components/EndTab.svelte';
  import FilmKey from './components/FilmKey.svelte';
  import Strip from './components/Strip.svelte';
  import ChevronLeft from '@lucide/svelte/icons/chevron-left';
  import { Aperture, Columns2, Copy, Download, FolderOpen, Images, LayoutTemplate, TriangleAlert, X } from '@lucide/svelte';
  import { FOLDERS } from './lib/panelwidth';
  import Splitter from './components/Splitter.svelte';
  import PositionLine from './components/PositionLine.svelte';
  import WorkingLine from './components/WorkingLine.svelte';
  import SettingsDialog from './components/SettingsDialog.svelte';
  import AddLibrary from './components/AddLibrary.svelte';
  import FirstScan from './components/FirstScan.svelte';
  import Opening from './components/Opening.svelte';
  import { libraries } from './lib/libraries.svelte';
  import ExportDialog from './components/ExportDialog.svelte';
  import Notices from './components/Notices.svelte';
  import Empty from 'rx-ui/Empty.svelte';
  import { delivery } from './lib/saved.svelte';
  import ExcludeDialog from './components/ExcludeDialog.svelte';
  import { forgetAllDetails, forgetDetails } from './components/ExifPanel.svelte';
  import KeywordList from './components/KeywordList.svelte';
  import FindSheet from './components/FindSheet.svelte';
  import KeywordsSheet from './components/KeywordsSheet.svelte';
  import ExportLayout from './layouts/ExportLayout.svelte';
  import LayoutKeys from './layouts/LayoutKeys.svelte';
  import LayoutPage from './layouts/LayoutPage.svelte';
  import PageSize from './layouts/PageSize.svelte';
  import { pictureUrl, type Listed } from './layouts/api';
  import { layouts } from './layouts/layouts.svelte';
  import { keywords as keywordLibrary, sameKeyword } from './lib/keywords.svelte';

  let libraryName = $state('Library');
  /** The running server's version (from the status), for the editor's bottom bar. */
  let serverVersion = $state('');
  /** The scan under way, and how the last one went (ScanKey). */
  let scan = $state.raw<Scan | null>(null);
  let lastScan = $state.raw<LastScan | null>(null);
  const scanning = $derived(scan !== null);
  /** A library's first scan: photos in it so far. */
  let photosFound = $state(0);
  const firstScan = $derived(scan !== null && scan.known === 0 && scan.folder === '');
  // What the status has to say about the library (Notices).
  let renamed = $state.raw<Renamed[]>([]);
  let restoring = $state.raw<Restoring | null>(null);
  /** The library's drive is not there. */
  let away = $state.raw<Away | null>(null);
  // Whether the folder list, and the open folder's photos, have arrived.
  // Until they have, an empty list means "not yet", not "none", so the
  // empty-folder message waits for them.
  let foldersLoaded = $state(false);
  let photosLoading = $state(false);
  // A folder that takes a while has the working line, and no words.
  $effect(() => {
    if (photosLoading || !foldersLoaded) return work.begin();
  });
  // A card being read, and an import that goes on with its window shut.
  $effect(() => {
    const p = importing.photos;
    const reading = importing.open !== null && !importing.error && !p?.read;
    waits.put('card', reading ? { words: p ? `Reading the card, ${p.shots.length.toLocaleString()} of ${p.total.toLocaleString()}` : 'Opening the card', part: p?.total ? p.shots.length / p.total : null } : null);
  });
  $effect(() => {
    const j = importing.running && importing.window === null ? importing.job : null;
    waits.put('import', j ? { part: j.total_bytes ? j.bytes / j.total_bytes : null } : null);
  });
  /** The folder itself could not be shown; what failed on it is a message. */
  let error = $state('');
  const refused = (what: string, e: unknown) => delivery.say(what, e instanceof Error ? e.message : String(e));
  // The folder tree arrives a level at a time (lib/tree.ts): the root,
  // then each folder's subfolders as it is opened. Only open folders'
  // levels are kept, and they are what a change reloads.
  let root = $state<Folder | null>(null);
  let levels = $state(new Map<number, Folder[]>());
  let treeOpen = $state(new Set<number>());
  // The open folder, with its subfolders (for the stage and the back arrow).
  let current = $state<Level | null>(null);

  let folderId = $state<number | null>(null);
  // "All photos below" (D-39): the open folder's grid holds every photo in
  // it and below it, by capture date. Address #/f/<id>/all.
  let below = $state(false);
  let photos = $state<Photo[]>([]);
  let loupe = $state<number | null>(null); // index into shown
  // The photo view over the strip's photos (its arrow), which may be in other
  // folders than the open one: a list of its own, with no address. With some
  // `many` marked, the keys work on those and the arrows go through those. `film`:
  // the strip shows under the photo.
  let viewing = $state.raw<(Marks & { list: Kept[]; film: boolean }) | null>(null);
  const viewed = $derived(viewing?.list[viewing.at] ?? null);
  /** Those gone through: the marked ones, or all. */
  const frames = $derived(!viewing ? [] : viewing.many.size ? viewing.list.filter((e) => viewing!.many.has(keyOf(e))) : viewing.list);
  /** Those the keys work on. */
  const inHand = $derived(viewing?.many.size ? frames : viewed ? [viewed] : []);
  // Undo (D-32): what each change replaced, newest last. Cleared when the
  // folder changes. (Not called `history`: that is the browser's.)
  let undoStack = $state<UndoStep[]>([]);

  // Server-side settings (SPEC D-23). Until they load, the defaults.
  let settings = $state<Settings>({
    auto_advance: false,
    backups: true,
    export_dir: null,
    downloads_dir: null,
    double_tap: 'pick',
    excluded: [],
    order: 'oldest',
    labels: ['glrx', 'phrx', 'snrx'],
    stacks: true,
    bursts: true,
    save_format: null,
    paper_unit: 'in',
    import_dir: null,
  });

  // The filter (ROADMAP 2.6). `members` are the photos it matched when it
  // was set, plus new arrivals that match; photos changed so they no longer
  // match stay among them until the filter changes (Phil, 2026-12-01), and
  // are marked. Null: no filter, everything shows.
  let filter = $state<Filter>(NO_FILTER);
  let members = $state<Set<number> | null>(null);
  // Stacks (D-22, D-46): one cell per shot, unless switched off in
  // Settings. Open stacks (expanded in the grid) show each file; which are
  // open is kept for the folder visit.
  let openStacks = $state(new Set<string>());
  const stacked = $derived(stack(photos, openStacks, settings.stacks));
  // Bursts (D-46): runs of frames, grouped over the stacks' cells, so a
  // burst of RAW+JPEG shots is a burst of stacks.
  let openBursts = $state(new Set<string>());
  const bursted = $derived(
    settings.bursts
      ? burst(stacked.cells, openBursts)
      : { cells: stacked.cells, burstOf: new Map<number, Burst>() },
  );
  // A photo's folded dupes are judged apart from it: when only they match, they
  // are what shows.
  const shown = $derived(
    members
      ? bursted.cells.flatMap((p) => {
          if (stackFiles(p).some((f) => members!.has(f.id))) return [p];
          // A folded burst holds every frame's, unfolded or not.
          const b = bursted.burstOf.get(p.id);
          const folded = !!b && !b.open;
          return (folded ? b.frames : [p]).flatMap((f) => {
            const s = stacked.stackOf.get(f.id);
            return s && (folded || !s.dupesOpen) ? s.dupes.filter((d) => members!.has(d.id) && (!s.open || d.dupe_of === f.id)) : [];
          });
        })
      : bursted.cells,
  );

  /** A photo's files: a closed stack's all, otherwise itself. */
  function stackFiles(p: Photo): Photo[] {
    const s = stacked.stackOf.get(p.id);
    return s && !s.open ? s.files : [p];
  }

  /** The grid index of the cell with file `id`, in a closed stack too: its
   *  cover changes with its edits, and an address may name either. */
  function cellWith(id: number | null | undefined): number {
    return shown.findIndex((c) => stackFiles(c).some((f) => f.id === id));
  }

  /** The files a decision on this cell changes: a closed burst's every
   *  frame (with their stacks), a closed stack's files, or the photo. */
  // The filter's keyword (D-66): which photos have it (or one under it),
  // from the server, fetched when the filter is set or refreshed. A stack
  // has it if any of its files does.
  let tagged = $state.raw<Set<number> | null>(null);
  let taggedSeq = 0;
  function hasKeyword(p: Photo): boolean {
    return !!tagged && filesOf(p).some((f) => tagged!.has(f.id));
  }

  // The filter's words (0.11.0, D-68): which photos in view match them,
  // from the server, fetched as the filter is set or refreshed. A stack
  // or burst matches if any of its files does.
  let found = $state.raw<Set<number> | null>(null);
  let foundSeq = 0;
  function hasWords(p: Photo): boolean {
    return !!found && filesOf(p).some((f) => found!.has(f.id));
  }

  /** What the filter is judged with: the server's keyword and words, and
   *  each cell's files (its type, camera, lens and date are any of theirs). */
  const judge: Judge<Photo> = { tagged: hasKeyword, found: hasWords, files: (p) => filesOf(p) };

  function filesOf(p: Photo): Photo[] {
    const b = bursted.burstOf.get(p.id);
    return b && !b.open ? b.frames.flatMap(stackFiles) : stackFiles(p);
  }

  /** How the grid draws a cell's group, if it is in one. */
  function groupOf(p: Photo) {
    const b = bursted.burstOf.get(p.id);
    if (b) return burstView(b);
    const s = stacked.stackOf.get(p.id);
    return s ? stackView(s, p) : null;
  }

  /** Its dupes' badge. Folded burst frames keep theirs to themselves. */
  function dupesOf(p: Photo) {
    const b = bursted.burstOf.get(p.id);
    const s = stacked.stackOf.get(p.id) ?? stacked.dupeIn.get(p.id);
    return s && !(b && !b.open) ? dupesView(s, p) : null;
  }

  /** Open or close a stack or burst in the grid, keeping the highlight on
   *  the same photo, or on the cell that now holds it. */
  function toggleGroup(key: string) {
    const at = cursor !== null ? shown[cursor] : null;
    if (key.startsWith('burst:')) {
      const next = new Set(openBursts);
      if (!next.delete(key)) next.add(key);
      openBursts = next;
    } else {
      const next = new Set(openStacks);
      if (!next.delete(key)) next.add(key);
      openStacks = next;
    }
    if (at) cursor = cellOf(at);
    ring = keepShown(ring, shownIds());
  }

  /** The grid index of the cell showing `p`: itself, or the closed stack
   *  or burst it is folded into. */
  function cellOf(p: Photo): number | null {
    const own = shown.findIndex((c) => c.id === p.id);
    if (own >= 0) return own;
    const inStack = stacked.stackOf.get(p.id) ?? stacked.dupeIn.get(p.id);
    const ids = new Set([p.id, ...(inStack ? inStack.files.map((f) => f.id) : [])]);
    for (const id of [...ids]) {
      const b = bursted.burstOf.get(id);
      if (b) for (const f of b.frames) ids.add(f.id);
    }
    const i = shown.findIndex((c) => ids.has(c.id));
    return i >= 0 ? i : null;
  }

  // Compare (D-46): over the photo view (C), or a closed burst's frames
  // (tapping its cell). `fromGrid`: closing goes back to the grid.
  let compare = $state<{ list: Photo[]; start: number; fromGrid: boolean } | null>(null);

  // --- layouts (SPEC section 16) ---------------------------------------------
  //
  // The green tab's Layout, or a photo's Layout key in the editor, asks for a
  // page's size and opens it with those photos. The page has an address of its
  // own (#/layout/<id>) over the folder, or the editor, it was opened from, which
  // stays as it was under it. In the grid a photo's layouts lie under it.

  /** The address says a layout is open. */
  let onLayout = $state(false);
  /** The grid's address, to go back to. */
  let gridHash = '#/';
  const layoutHash = (id: number) => `#/layout/${id}`;

  /** The size of a new page for these; for one photo, the layouts it is on too. */
  function layOut(photos: Photo[], pages: number[] = []) {
    layouts.sizing = { photos, layouts: pages };
  }
  /** What is on the strip, as a layout takes it. */
  const forLayout = () => [strip.photos.map((e) => e.one), strip.layouts.map((l) => l.id)] as const;
  /** The layouts the photo waiting for a page is on. */
  const existing = $derived.by(() => {
    const s = layouts.sizing;
    return s?.photos.length === 1 && !s.layouts.length ? (layoutsOn.get(s.photos[0].id) ?? []) : [];
  });
  /** What was on the strip before photos were picked for a layout: put aside
   *  meanwhile, and back after. */
  let stripBar = $state<Strip>();
  let aside: typeof strip.list = [];
  /** More photos for the open layout: picked in the grid, on an empty strip. */
  function pickMore() {
    if (!layouts.open) return;
    layouts.adding = { id: layouts.open.id, name: layouts.name };
    aside = strip.list;
    strip.clear();
    strip.on = true;
    editing = editList = viewing = compare = null;
    goTo(gridHash.replace(/\/p\/\d+/, ''));
  }
  function backToLayout(id: number) {
    strip.list = aside;
    aside = [];
    strip.hide();
    goTo(layoutHash(id));
  }
  /** Add: the strip's photos, to the layout they were picked for. */
  async function addPicked() {
    const [photos, pages] = forLayout();
    const id = await layouts.addTo(photos.map((p) => p.id), pages);
    if (id !== null) backToLayout(id);
  }
  function stopAdding() {
    const id = layouts.adding?.id;
    layouts.adding = null;
    if (id !== undefined) backToLayout(id);
  }
  /** The editor's Layout key. */
  async function layPhoto() {
    const p = editing !== null ? editPhotos[editing] : undefined;
    if (!p) return;
    await editStore.flush();
    // A canvas from before layouts becomes one, everything where it was.
    const paper = editStore.paper;
    if (paper) {
      const id = await layouts.fromPaper(p.id, paper);
      if (id === null) return delivery.say('Not made', layouts.error);
      editStore.takePaper();
      await editStore.flush();
      return goTo(layoutHash(id));
    }
    layOut([p]);
  }
  /** The open layout goes for good; its photos and what was exported stay. */
  async function deleteLayout() {
    const id = layouts.open?.id;
    if (id === undefined) return;
    await layouts.go(null); // with a last save of its own
    goTo(gridHash);
    await layouts.remove(id);
  }
  async function makeLayout(w: number, h: number, dpi: number, fit: boolean, name: string) {
    const id = await layouts.make(w, h, dpi, fit, name);
    if (id !== null) goTo(layoutHash(id));
  }

  /** Which layouts each photo is on. */
  const layoutsOn = $derived.by(() => {
    const on = new Map<number, Listed[]>();
    for (const l of layouts.list) for (const id of l.photos) on.set(id, [...(on.get(id) ?? []), l]);
    return on;
  });
  /** With the filter's Layouts on, those in the grid before the photos: every one
   *  in All photos, or those with a photo of this folder. One with nothing on its
   *  page yet is in any. */
  const lead = $derived.by(() => {
    if (!filter.layouts) return null;
    if (allOpen) return layouts.list;
    const here = new Set(photos.map((p) => p.id));
    return layouts.list.filter((l) => !l.photos.length || l.photos.some((id) => here.has(id)));
  });
  /** The photos whose layouts are unfolded in the grid. */
  let unfolded = $state.raw<ReadonlySet<number>>(new Set());
  /** The layouts under a cell: those of any of its files. */
  function layoutsUnder(p: Photo): { list: Listed[]; open: boolean } | null {
    if (!layoutsOn.size) return null;
    const files = filesOf(p);
    const list = [...new Set(files.flatMap((f) => layoutsOn.get(f.id) ?? []))];
    return list.length ? { list, open: files.some((f) => unfolded.has(f.id)) } : null;
  }
  function unfold(p: Photo) {
    const ids = filesOf(p).map((f) => f.id);
    const next = new Set(unfolded);
    const open = ids.some((id) => next.has(id));
    for (const id of ids) if (open) next.delete(id);
      else next.add(id);
    unfolded = next;
  }
  /** A layout's own cell: opened, or with the strip out put on it as it is. */
  function tapLayout(l: Listed) {
    if (strip.on) strip.toggleLayout(l);
    else goTo(layoutHash(l.id));
  }
  $effect(() => {
    const now = layouts.list;
    untrack(() => strip.meetLayouts(now));
  });
  $effect(() => {
    const p = editing !== null ? editPhotos[editing] : undefined;
    editStore.layouts = p ? (layoutsOn.get(p.id)?.length ?? 0) : 0;
  });

  /** The layout the open photo was exported from, if it was. */
  const madeFrom = $derived(loupe !== null && shown[loupe] ? layouts.list.find((l) => l.exports.includes(shown[loupe!].id)) : undefined);

  /** A layout's photo in the editor. Its edit is the library's, as from the grid. */
  let slotOpen = $state.raw<{ photo: Photo; preview: string } | null>(null);
  async function editSlot(slot: string) {
    const [l, s] = [layouts.open, layouts.slotOf(slot)];
    if (!l || !s) return;
    try {
      if (s.layout_id !== null) return goTo(layoutHash(s.layout_id));
      if (s.photo_id === null) return;
      const photo = await getPhoto(s.photo_id);
      if (!editable(photo)) return sayLeftOut([photo]);
      editStore.onLayout = true;
      slotOpen = { photo, preview: pictureUrl(l.id, s, 1600) };
    } catch (e) {
      refused(s.name, e);
    }
  }
  async function closeSlot() {
    const s = slotOpen;
    if (!s) return;
    await editStore.flush();
    slotOpen = null;
    await tick(); // the editor closes, with a last save of its own
    await settled(s.photo.id);
    editStore.onLayout = false;
    await layouts.edited();
  }

  // --- edit mode (SPEC section 15, D-49) ------------------------------------
  //
  // Edit mode works on the grid's cells (a stack's cover, a burst's shown
  // frame), from the green tab or E, in the grid or the photo view. It sits
  // under the top bar, whose green tab becomes Export and whose breadcrumbs
  // leave it.

  /** Edit, going through the strip: the marked ones or all, from the one in view. */
  function editViewed() {
    if (!viewed) return;
    if (!editable(viewed.one)) return sayLeftOut([viewed.one]);
    editThese(frames, viewed.one);
  }

  /** The editor, for the green tab's Export. */
  let editor = $state<Editor>();

  /** Where in the edit strip the photo being edited is, or null outside
   *  edit mode. */
  let editing = $state<number | null>(null);
  /** The edit strip: the selection when several are selected (edited one
   *  by one, never as a batch: D-51), or null for the whole grid. */
  let editList = $state<Photo[] | null>(null);
  /** Which file of each closed stack is edited, settled as edit mode opens:
   *  taking an edit back must not change the photo under the hand. */
  let editAs = $state.raw<Map<string, Photo['id']> | null>(null);
  const editChoice = () => new Map([...stacked.stackOf.values()].map((s) => [s.key, editFile(s.files).id]));
  /** The file Edit opens for a cell: a RAW and JPEG shot's raw (editFile). */
  function toEdit(p: Photo): Photo {
    const s = stacked.stackOf.get(p.id);
    if (!s || s.open) return p;
    const id = editAs?.get(s.key);
    return s.files.find((f) => f.id === id) ?? editFile(s.files);
  }
  /** A closed stack's cover changes as it gets or loses an edit: what is
   *  selected, and the strip of the open photo, stay on the same cells. */
  function keepCells() {
    const cells = new Map(shown.flatMap((c) => stackFiles(c).map((f) => [f.id, c] as const)));
    ring = new Set([...ring].map((id) => cells.get(id)?.id ?? id));
  }
  const editPhotos = $derived(editList ? editList.filter(editable) : shown.filter(editable).map(toEdit));

  /** Say which of these are not edited here, and why, if any are. */
  function sayLeftOut(list: Photo[]) {
    const note = leftOut(list);
    if (note) delivery.tell(...note);
  }

  /** Edit cell `i` of the grid, with the whole grid in the strip. */
  function openEdit(i: number | null) {
    if (i === null || !shown[i]) return;
    if (!editable(shown[i])) return sayLeftOut([shown[i]]);
    if (loupe !== null) closePhoto();
    viewing = compare = null;
    cursor = i;
    editList = null;
    editAs = editChoice();
    editing = editPhotos.indexOf(toEdit(shown[i]));
  }

  /** Edit the selection: one photo with the grid in the strip, or the strip's
   *  photos as a list of their own, starting from the one last chosen. */
  function editSelection() {
    if (!strip.on) return openEdit(shown.findIndex((p) => ring.has(p.id)));
    if (!strip.photos.length && strip.layouts[0]) return goTo(layoutHash(strip.layouts[0].id));
    sayLeftOut(strip.photos.map((e) => e.one));
    editThese(strip.photos, cursor !== null ? shown[cursor] : null);
  }
  function editThese(from: Kept[], at: Photo | null) {
    const list = from.filter((e) => editable(e.one));
    if (!list.length) return;
    if (loupe !== null) closePhoto();
    viewing = compare = null;
    editList = list.map((e) => e.one);
    editing = Math.max(0, list.findIndex((e) => e.files.some((f) => f.id === at?.id)));
  }

  /** The green tab where there is nothing to edit: there, and off. */
  const noWays: Way[] = [{ name: 'Edit', Icon: Aperture, enabled: false, title: 'Edit', run: () => {} }];
  /** The green tab over the grid and over a photo: where to go with what is chosen.
   *  One photo goes straight to Edit, which has a Layout key; what is on the strip
   *  has a drawer. A new place is one more line. */
  const ways = $derived.by((): Way[] => {
    const one = loupe !== null ? shown[loupe] : undefined;
    const way = (edit: Omit<Way, 'name' | 'Icon'>, run: () => void): Way[] => [
      { name: 'Edit', Icon: Aperture, ...edit },
      { name: 'Layout', Icon: LayoutTemplate, enabled: edit.enabled, title: edit.enabled ? 'Put it on a page' : edit.title, run },
    ];
    /** One that cannot be edited here can still go on a page. */
    const alone = (all: Way[]) => (all[0].off ? all : all.slice(0, 1));
    const title = (p: Photo) => (editable(p) ? 'Edit (E)' : whyNot(p));
    if (viewed) {
      const all = way({ enabled: true, off: !editable(viewed.one), title: title(viewed.one), run: editViewed }, () => layOut(frames.map((e) => e.one)));
      return frames.length > 1 ? all : alone(all);
    }
    if (one) return alone(way({ enabled: true, off: !editable(one), title: title(one), run: () => openEdit(loupe) }, () => layOut([toEdit(one)])));
    if (strip.on) {
      const all = way(
        {
          enabled: strip.list.length > 0,
          off: strip.photos.length > 0 && !strip.photos.some((e) => editable(e.one)),
          title: strip.list.length ? "Edit the strip's photos, one by one (E)" : 'Select a photo to edit',
          run: editSelection,
        },
        () => layOut(...forLayout()),
      );
      return [...all, { name: 'Export', Icon: Download, enabled: strip.list.length > 0, title: 'Export them: the files, a list or a PDF', run: () => exportThese(strip.list) }];
    }
    // Off with nothing selected: you edit what you chose (D-51).
    const chosen = folderId !== null ? shown.find((p) => ring.has(p.id)) : undefined;
    return alone(way({ enabled: !!chosen, off: !!chosen && !editable(chosen), title: chosen ? `Edit ${toEdit(chosen).name} (E)` : 'Select a photo to edit', run: editSelection }, () => chosen && layOut([toEdit(chosen)])));
  });

  function closeEdit() {
    const p = editing !== null ? editPhotos[editing] : undefined;
    const i = p ? cellOf(p) : null;
    if (i !== null) {
      cursor = i;
      // Back in the grid on the photo last edited, unless several were.
      if (byTouch() && !info) clearRing();
      else ring = new Set([shown[i].id]);
    }
    editing = null;
    editList = null;
    editAs = null;
  }

  /**
   * Desktop app: open the project it was started with (a double-clicked
   * `.phrx`, D-86), if one is waiting, straight into Edit. In the library
   * and shown in the grid, it is edited there; anywhere else, in a strip
   * of its own. On a Mac the file can also arrive while the app runs:
   * the app then sends `photorx-launch`, and this asks again.
   */
  async function openLaunched() {
    try {
      const path = await launchFile();
      if (!path) return;
      const p = await openProject(path);
      if (loupe !== null) closePhoto();
      compare = null;
      const i = shown.findIndex((q) => q.id === p.id);
      if (i >= 0) return openEdit(i);
      editList = [p];
      editing = 0;
    } catch (e) {
      refused('Not opened', e);
    }
  }

  /** A saved edit: the photo's thumbnails change, here and in the grid. */
  function editSaved(id: number, edited: number | null) {
    for (const p of [photos.find((q) => q.id === id), strip.find(id)]) if (p) p.edited = edited;
  }

  /** The open photo beside the next one. */
  function compareNext() {
    if (viewed) compare = { list: frames.map((e) => e.cell), start: frames.indexOf(viewed), fromGrid: false };
    else if (loupe !== null) compare = { list: shown, start: loupe, fromGrid: false };
  }

  function closeCompare(kept: Photo) {
    const c = compare;
    compare = null;
    if (!c) return;
    if (viewing) {
      const at = viewing.list.findIndex((e) => e.cell.id === kept.id);
      if (at >= 0) viewing = { ...viewing, at };
      return;
    }
    const i = cellOf(kept);
    if (c.fromGrid) cursor = i;
    else if (loupe !== null) movePhoto(i ?? loupe);
  }
  const stale = $derived.by(() => {
    let count = 0;
    let flag = false;
    let color = false;
    let stars = false;
    let edited = false;
    let keyword = false;
    let find = false;
    if (members) {
      for (const p of shown) {
        const m = mismatch(p, filter, judge);
        if (m) {
          count++;
          flag ||= m.flag;
          color ||= m.color;
          stars ||= m.stars;
          edited ||= m.edited;
          keyword ||= m.keyword;
          find ||= m.find;
        }
      }
    }
    return { count, flag, color, stars, edited, keyword, find };
  });
  let filterHeight = $state(0);
  let subfoldersHeight = $state(0);
  // The current photo: the grid's highlight, the one open in the loupe, or
  // the one last open. The loupe and the grid share it, so closing the
  // loupe leaves the highlight where you were.
  let cursor = $state<number | null>(null);

  // The selection (D-51). A long press, a second photo (Ctrl, Shift, a sweep) or
  // the film key takes the strip out: what is selected is then what is on it, from
  // any folder, a tap adds or takes out, and its tools act on it. Put away (Done,
  // Escape) it keeps its photos. Without it there is only the `ring`: the photo
  // last clicked, by its cell, which Edit and the culling keys act on. The cursor
  // above is the anchor: the one last chosen.
  let ring = $state.raw(new Set<number>());
  const NONE: ReadonlySet<number> = new Set();
  /** The cells with a file on the strip, whether it is out or not. */
  const onStrip = $derived(strip.ids.size ? new Set(shown.filter((c) => filesOf(c).some((f) => strip.ids.has(f.id))).map((c) => c.id)) : NONE);
  const selected = $derived(strip.on ? onStrip : ring);
  const shownIds = () => shown.map((p) => p.id);
  const asCell = (p: Photo): Cell => ({ cell: p, files: filesOf(p), one: toEdit(p) });
  const kept = (p: Photo): Kept => ({ kind: 'photo', ...asCell(p) });

  /** Select these cells of the grid. More than one takes the strip out. */
  function select(next: ReadonlySet<number>) {
    if (!strip.on && next.size <= 1) {
      ring = new Set(next);
      return;
    }
    const was = onStrip;
    // What is on it from before it came out stays.
    if (strip.on) strip.drop(shown.filter((c) => was.has(c.id) && !next.has(c.id)).flatMap(filesOf));
    strip.add(shown.filter((c) => next.has(c.id) && !was.has(c.id)).map(asCell));
    strip.on = true;
    ring = new Set();
  }

  // On a phone a tap opens a photo and a long press starts selecting.
  // `touchUI`: the grid was last used by finger, so returning from the loupe or
  // the editor leaves no ring.
  let touchUI = false;
  /** A phone or tablet (a finger is the main pointer), or the grid last
   *  used by finger: coming back to the grid starts fresh (Phil,
   *  2026-12-04: "like a clear grid"), with nothing selected. Not from the
   *  last tap alone: a page reloaded in the loupe has had no tap. */
  const byTouch = () => touchUI || matchMedia('(pointer: coarse)').matches;

  /** A cell was tapped or clicked: select, or open it. */
  function onchoose(i: number, how: Choose) {
    touchUI = how.touch;
    shiftFrom = null;
    keyed = false;
    const r = choose(shownIds(), selected, cursor, i, how, strip.on, info);
    if ('open' in r) {
      openPhoto(r.open);
      return;
    }
    select(r.selected);
    cursor = r.anchor ?? cursor;
  }

  // The bottom bar (InfoBar): one for the grid and the photo view, so it
  // stays open from photo to photo and between the two. Open or closed is
  // kept per device; storage can be unavailable (private mode), and then it
  // just starts closed.
  const INFO_KEY = 'photorx.infobar';
  let info = $state(readInfo());
  let infoBar = $state<InfoBar>();
  /** The folder list's width beside the grid, set by its divider. */
  let foldersW = $state(FOLDERS.start);
  let resizing = $state(false);
  let infoRoom = $state(0);
  let infoSettled = $state(0);
  const infoShown = $derived(!onLayout && folderId !== null && shown.length > 0 && editing === null && !compare);
  const infoAt = $derived(loupe ?? cursor);
  const infoPhoto = $derived(viewed ? viewed.cell : infoAt !== null ? (shown[infoAt] ?? null) : null);
  const infoNear = $derived.by(() => {
    if (viewing) return [1, -1].map((d) => frames[frames.indexOf(viewed!) + d]?.cell.id).filter((n) => n !== undefined);
    if (infoAt === null) return [];
    return [shown[infoAt + 1]?.id, shown[infoAt - 1]?.id].filter((n) => n !== undefined);
  });
  function readInfo(): boolean {
    try {
      return localStorage.getItem(INFO_KEY) === '1';
    } catch {
      return false;
    }
  }

  function toggleInfo() {
    info = !info;
    try {
      localStorage.setItem(INFO_KEY, info ? '1' : '0');
    } catch {
      /* not remembered; fine */
    }
    if (loupe !== null || viewing || strip.on) return;
    // In the grid it needs a photo: the current one, or the first in view.
    if (info && infoAt === null) showInfoOf(Math.max(0, gridFirstVisible));
    // Closed on a phone: a clear grid again, where a tap opens.
    else if (!info && byTouch()) clearRing();
  }

  /** On a phone the ring is only the open bar's photo, not a selection to
   *  clear: the filter deck says nothing of it, or it would grow a row and
   *  push the grid down as the bar opens. */
  const infoRing = $derived(info && ring.size === 1 && byTouch());

  /** The grid's photo in the bar, wearing the ring. */
  function showInfoOf(i: number) {
    if (!shown[i]) return;
    cursor = i;
    if (!strip.on) ring = new Set([shown[i].id]);
  }

  /** The bar, open, with the cursor in its keyword field (K). */
  function infoKeywords() {
    if (!info) toggleInfo();
    void infoBar?.focusKeywords();
  }

  /** Enter in an empty keyword field: the next photo, or the one before. */
  function infoStep(dir: 1 | -1) {
    if (viewed) return viewFrame(frames.indexOf(viewed) + dir);
    if (infoAt === null) return;
    if (loupe === null) {
      showInfoOf(infoAt + dir);
      return;
    }
    if (shown[loupe + dir]) movePhoto(loupe + dir);
  }

  /** A cell was held down: the strip comes out with it on it (or, already out,
   *  it is added, so a hold and slide adds a run, 0.11.0). */
  function onhold(i: number) {
    touchUI = true;
    keyed = false;
    const starting = !strip.on;
    strip.add([asCell(shown[i])]);
    strip.on = true;
    ring = new Set();
    cursor = i;
    // The bottom bar closes: with the strip there too, it would leave about
    // one row of photos to choose from.
    if (starting && info) toggleInfo();
  }

  // Sweeping (0.11.0): a drag across the grid selects the run it covers,
  // added to what is on the strip (`sweepBase`).
  let sweepBase: ReadonlySet<number> = NONE;
  function onsweep(from: number, to: number, add: boolean, phase: 'start' | 'move' | 'end') {
    if (phase === 'start') {
      sweepBase = new Set([...onStrip, ...(add ? ring : [])]);
      cursor = from;
      keyed = false;
    }
    select(sweep(shownIds(), sweepBase, from, to));
    if (phase === 'end') {
      cursor = to;
      shiftFrom = from;
    }
  }

  /** Everything shown, selected (Ctrl+A, or All in select mode). */
  function selectAll() {
    if (!shown.length && !lead?.length) return;
    strip.add(shown.map(asCell));
    strip.addLayouts(lead ?? []);
    strip.on = true;
    ring = new Set();
    if (cursor === null) cursor = 0;
  }

  /** Off the strip, whatever of what is shown is on it: the rest, from other
   *  folders, stays. */
  function selectNone() {
    strip.drop(shown.flatMap(filesOf));
    strip.dropLayouts(new Set(lead?.map((l) => l.id)));
  }
  const allSelected = $derived(onStrip.size === shown.length && (lead ?? []).every((l) => strip.layoutIds.has(l.id)));
  const noneSelected = $derived(!onStrip.size && !lead?.some((l) => strip.layoutIds.has(l.id)));

  // Shift with an arrow key grows the selection from where it began, as
  // in Finder: `shiftFrom` is that cell, kept while Shift-arrows go on.
  let shiftFrom: number | null = null;
  let shiftBase: ReadonlySet<number> = NONE;
  /** The arrow keys moved the cursor: with the strip out the grid draws it. */
  let keyed = $state(false);

  function clearRing() {
    ring = new Set();
    cursor = null;
  }
  /** The film key, X and Escape: the strip out, or away with what is on it. */
  function toggleStrip() {
    if (strip.on) {
      strip.hide();
    } else {
      // The photo with the ring is the first on it.
      strip.add(shown.filter((p) => ring.has(p.id)).map(asCell));
      strip.on = true;
      if (info) toggleInfo();
    }
    clearRing();
  }

  // A click on the grid's empty space (between or below the photos)
  // clears the selection, as in a file manager (Phil, 2026-12-06). Only
  // a mouse click that started there too: a sweep from a photo that ends
  // in a gap is not one, nor is a finger's tap while scrolling.
  let downOnEmpty = false;
  const empty = (t: EventTarget | null) =>
    t instanceof Element && !t.closest('button, a, input, select, textarea, label, [role="button"]');
  function stageDown(e: PointerEvent) {
    downOnEmpty = e.pointerType === 'mouse' && e.button === 0 && empty(e.target);
  }
  function stageClick(e: MouseEvent) {
    if (downOnEmpty && empty(e.target) && !e.shiftKey && !e.metaKey && !e.ctrlKey && !strip.on && ring.size > 0) {
      clearRing();
    }
    downOnEmpty = false;
  }

  /** Go through the strip's photos one by one, from the one that is open if it is on it,
   *  or the first. */
  function viewStrip() {
    flushMove();
    const open = loupe !== null ? shown[loupe]?.id : undefined;
    const at = Math.max(0, strip.photos.findIndex((e) => e.files.some((f) => f.id === open)));
    if (strip.photos.length) viewing = { list: strip.photos, at, many: new Set(), film: true };
  }
  /** Off the strip, while going through it. With none left, back to where that began. */
  function takeOff(keys: ReadonlySet<string>) {
    if (!viewing) return;
    flushMove();
    strip.list = strip.list.filter((e) => !keys.has(keyOf(e)));
    const left = takenOff(viewing.list, viewing, keys);
    viewing = left && { ...viewing, ...left };
    if (!strip.list.length) strip.hide();
  }
  function viewTo(at: number) {
    clearTimeout(pendingTimer);
    pendingTo = null;
    if (viewing?.list[at]) viewing = { ...viewing, at };
  }
  /** The `i`th of those gone through. */
  function viewFrame(i: number) {
    if (viewing && frames[i]) viewTo(viewing.list.indexOf(frames[i]));
  }
  function mark(i: number, run: boolean) {
    flushMove();
    if (viewing) viewing = { ...viewing, ...marked(viewing.list.map(keyOf), viewing, i, run) };
  }
  function markAll() {
    flushMove();
    if (viewing) viewing = { ...viewing, many: new Set(viewing.many.size === viewing.list.length ? [] : viewing.list.map(keyOf)) };
  }
  /** The film key. In the grid the strip comes out or goes. Where there is none, over a
   *  photo or the folders, it shows the strip's photos, and over a photo goes back to it. */
  function toggleFilm() {
    if (!viewing) return loupe !== null || folderId === null ? viewStrip() : toggleStrip();
    if (loupe !== null) viewing = null;
    else viewing = { ...viewing, film: !viewing.film, many: new Set() };
  }
  function decideViewed(patch: DecisionPatch, advance: boolean) {
    if (!viewing || !viewed) return;
    if (viewing.many.size) return void change(viewed.cell, inHand.flatMap((e) => e.files), patch);
    const next = viewing.at + 1;
    if ((advance || settings.auto_advance) && viewing.list[next]) moveSoon(next, patch);
    void change(viewed.cell, viewed.files, patch);
  }

  // The grid's scroll position, 0 to 1, for the position line; null when
  // everything fits and there is nowhere to go.
  let scrolled = $state<number | null>(null);
  function readScroll() {
    const el = gridEl;
    const room = el ? el.scrollHeight - el.clientHeight : 0;
    scrolled = el && room > 1 ? el.scrollTop / room : null;
  }
  $effect(() => {
    const el = gridEl;
    if (!el) return;
    el.addEventListener('scroll', readScroll, { passive: true });
    const ro = new ResizeObserver(readScroll);
    ro.observe(el);
    return () => {
      el.removeEventListener('scroll', readScroll);
      ro.disconnect();
    };
  });
  // The content's height changes as photos arrive, the filter changes or
  // the size does, without a scroll: read again once it is drawn.
  $effect(() => {
    void shown.length;
    void folderId;
    void gridSize.cell;
    requestAnimationFrame(readScroll);
  });

  // Where the grid's position line puts its marker: the scroll position.
  // (The photo view draws its own.)
  // The green tab is Done while a mask is worked on, and Export the moment
  // it ends: the second tap of a double tap is not for Export.
  let maskEnded = -Infinity;
  function endMask() {
    if (performance.now() - maskEnded < 500) return;
    maskEnded = performance.now();
    if (editApp.collage) editApp.stopCollage();
    else editApp.stopMasking();
  }
  function showExport() {
    if (performance.now() - maskEnded > 500) editor?.showExport();
  }

  /** The film key is there: the strip is out, or put away with something on it. Only
   *  photos can be gone through where there is no grid. Not while they are picked for
   *  a layout, which needs the strip. */
  const filmed = $derived(!layouts.sizing && !layouts.adding && (folderId !== null && loupe === null ? strip.on || strip.list.length > 0 : strip.photos.length > 0));

  /** Where the position line stops: at the top bar's green tab (TopBar). */
  let tabEdge = $state(0);
  const position = $derived(shown.length < 2 || loupe !== null || viewing || onLayout ? null : scrolled);
  let gridColumns = $state(1);
  let gridFirstVisible = $state(0);
  let gridEl = $state<HTMLElement>();
  let listEl = $state<HTMLElement>();
  // True when the open photo was opened from the grid in this session, so
  // closing it can simply go Back. False after a reload on a photo link.
  let pushedPhoto = false;
  // The server's change counter as of our last load, and how many decisions
  // are still being saved (a reload waits for them, so it cannot show a
  // value from before the save).
  let generation = -1;
  let treeSeen = '';
  let saving = 0;
  // The grid's order (0.4.0): a setting, in Settings > Culling.
  const order: Order = $derived(settings.order);
  let settingsDialog = $state<SettingsDialog>();
  let addLibrary = $state<AddLibrary>();
  let exportDialog = $state<ExportDialog>();
  let excludeDialog = $state<ExcludeDialog>();
  let keywordsSheet = $state<KeywordsSheet>();
  let keywordList = $state<KeywordList>();
  let findSheet = $state<FindSheet>();

  /** A keyword renamed in the list: the filter follows it (and those under it). */
  function keywordRenamed(from: string, to: string) {
    forgetAllDetails();
    const k = filter.keyword;
    if (!k) return;
    if (sameKeyword(k, from)) void setFilter({ ...filter, keyword: to });
    else if (sameKeyword(k.slice(0, from.length + 1), `${from}/`))
      void setFilter({ ...filter, keyword: to + k.slice(from.length) });
  }

  /** A keyword deleted: a filter on it, or under it, has nothing to show. */
  function keywordDeleted(path: string) {
    forgetAllDetails();
    const k = filter.keyword;
    if (k && (sameKeyword(k, path) || sameKeyword(k.slice(0, path.length + 1), `${path}/`))) {
      const { keyword: _, ...rest } = filter;
      void setFilter(rest);
    }
  }

  /** The deck's Keywords: the sheet, for these. */
  function keywordsFor(of: Kept[]) {
    if (of.length) void keywordsSheet?.show(of.map((e) => e.cell.id));
  }

  /** The sheet put a keyword on or took it off some photos: one undo step,
   *  led by the photo at the cursor (or the first changed). */
  function keywordChanged(change: { path: string; added: boolean; ids: number[] }) {
    forgetDetails(change.ids);
    const lead =
      (cursor !== null && change.ids.includes(shown[cursor]?.id) ? shown[cursor] : null) ??
      photoOf(change.ids[0]);
    if (!lead) return;
    const now = { flag: lead.flag, rating: lead.rating, color: lead.color };
    undoStack = remember(undoStack, { id: lead.id, before: now, keyword: change }, now);
  }

  /** Exclude a folder (D-38), after the dialog confirms. The server
   *  rescans it; the next poll, soon after, drops it from the tree. If the
   *  open folder is in it, go back to the folder list. */
  async function exclude(f: Folder) {
    // From the server, not this page's copy, which may be older.
    const now = (await getSettings()).settings.excluded;
    const view = await updateSettings({ excluded: [...now, f.path] });
    settings = view.settings;
    if (folder && (folder.path === f.path || folder.path.startsWith(`${f.path}/`))) {
      goTo('#/');
    }
    setTimeout(poll, 300);
  }

  /** The deck's Export (SPEC D-30), into a subfolder named after this folder
   *  unless changed. A stack exports all its files (D-25). */
  function exportThese(all: readonly Entry[]) {
    const of = photosOf(all);
    void exportDialog?.show({
      ids: of.flatMap((e) => e.files).map((p) => p.id),
      // A contact sheet shows the cells: a stack once, by its cover.
      cells: of.map((e) => e.cell.id),
      pages: leavesOf(all),
      subfolder: folder?.path ? folder.path.slice(folder.path.lastIndexOf('/') + 1) : libraryName,
    });
  }

  const folder = $derived(current?.folder.id === folderId ? current.folder : null);
  /** The whole library is open (All photos, 0.11.0). */
  const allOpen = $derived(below && root !== null && folderId === root.id);

  // The breadcrumbs. A folder says its own path and its parent's id; the ids
  // further up come from the tree, or are asked for (a folder opened from its
  // address, with the tree still closed).
  let above = $state<Map<string, Folder>>(new Map());
  const known = $derived.by(() => {
    const ids = new Map([...above].map(([path, f]) => [path, f.id]));
    for (const list of levels.values()) for (const f of list) ids.set(f.path, f.id);
    if (root) ids.set(root.path, root.id);
    if (folder) ids.set(folder.path, folder.id);
    return ids;
  });
  // It and its parents are also opened in the folder list, so the list shows
  // where you are: once, on the way in, so one you then close stays closed.
  let revealed: number | null = null;
  $effect(() => {
    const at = folder;
    if (at) untrack(() => void climb(at));
    else if (folderId === null) revealed = null;
  });
  async function climb(from: Folder) {
    const parents: number[] = [];
    let at = from;
    while (at.path !== '' && at.parent !== null) {
      parents.push(at.parent);
      const up = at.path.slice(0, Math.max(0, at.path.lastIndexOf('/')));
      if (up === '') break; // the folder list has the rest
      const got = above.get(up) ?? (await getFolder(at.parent).catch(() => null))?.folder;
      if (!got) return; // it stays words
      if (above.get(up)?.id !== got.id) above = new Map(above).set(up, got);
      at = got;
    }
    if (revealed === from.id || folderId !== from.id) return;
    revealed = from.id;
    if (from.subfolders > 0 && !below) parents.push(from.id);
    const shut = parents.filter((id) => !treeOpen.has(id));
    if (shut.length) {
      treeOpen = new Set([...treeOpen, ...shut]);
      await Promise.all(shut.filter((id) => !levels.has(id)).map(loadLevel));
    }
    await tick();
    listEl?.querySelector('[aria-current="page"]')?.scrollIntoView({ block: 'nearest' });
  }
  const crumbs = $derived(
    onLayout
    ? [{ label: (editing !== null && editPhotos[editing]?.name) || folder?.path?.split('/').at(-1) || (allOpen || folderId !== null ? libraryName : 'Folders'), back: true }, { label: slotOpen ? slotOpen.photo.name : layouts.name || 'Layout' }]
    : importing.open !== null
    ? [{ label: 'Folders', href: '#/' }, { label: importing.card?.name ?? 'Card' }]
    : crumbsFor({
      path: folder?.path ?? null,
      below,
      all: allOpen,
      library: libraryName,
      photo: (editing !== null ? editPhotos[editing] : viewed ? viewed.one : loupe !== null && shown[loupe] ? rawFirst(stackFiles(shown[loupe]))[0] : null) ?? null,
      idOf: (path) => known.get(path),
    }),
  );
  /** The last crumb but one, at a photo: back to where it was opened. */
  function leavePhoto() {
    if (layouts.sizing) return void (layouts.sizing = null);
    if (slotOpen) return void closeSlot();
    if (onLayout) return goTo(gridHash);
    if (editing !== null) closeEdit();
    else if (viewing) viewing = null;
    else closePhoto();
  }

  // Subfolders of the open folder that hold photos somewhere below them.
  // Not in "All photos below": the grid already holds theirs.
  const subfolders = $derived(folder && current && !below ? byName(current.children) : []);
  /** The filter rows show. In a folder of subfolders only too, resting: every
   *  folder's page looks alike, and it says the photos would be under them. */
  const filterRows = $derived(
    importing.open === null && !error && folderId !== null && (photos.length > 0 || subfolders.length > 0),
  );
  /** They stand above what scrolls, so its scroll bar starts below them and is
   *  never behind them. Under a list of subfolders, which scrolls away, they
   *  are in what scrolls, and stick to its top. */
  const rowsApart = $derived(filterRows && subfolders.length === 0);

  // --- address bar -------------------------------------------------------

  function parseHash(): { f: number | null; all: boolean; p: number | null; q: string } {
    const m = location.hash.match(/^#\/f\/(\d+)(\/all)?(?:\/p\/(\d+))?(?:\?(.*))?$/);
    return {
      f: m ? Number(m[1]) : null,
      all: Boolean(m?.[2]),
      p: m?.[3] ? Number(m[3]) : null,
      q: m?.[4] ?? '',
    };
  }

  /** The address for the open folder, a photo in it, and the filter. */
  function hashFor(photoId: number | null): string {
    const q = toQuery(filter);
    const all = below ? '/all' : '';
    return `#/f/${folderId}${all}${photoId !== null ? `/p/${photoId}` : ''}${q ? `?${q}` : ''}`;
  }

  // Changing folders (Phil, 2026-12-01: no flash between pages): the next
  // folder's photos and subfolders are fetched while the current one stays
  // on screen, then both are shown at once. Only a slow answer (SLOW_MS)
  // clears the screen to say it is loading.
  const SLOW_MS = 400;
  // Each folder change gets a number; an answer for an older one is dropped
  // (a quicker click on another folder wins).
  let loadSeq = 0;
  let streaming: AbortController | null = null;
  let slowTimer: ReturnType<typeof setTimeout> | undefined;

  /** Show a folder: its photos and its level of the tree, fresh state. */
  function showFolder(
    f: number | null,
    list: Photo[],
    level: Level | null,
    loading = false,
    all = false,
  ) {
    folderId = f;
    below = all;
    photos = list;
    current = level;
    photosLoading = loading;
    loupe = null;
    compare = null;
    editing = null;
    editList = null;
    clearRing();
    viewing = null;
    strip.meet(photos);
    undoStack = [];
    touched.clear();
    unfolded = new Set();
    openStacks = new Set();
    openBursts = new Set();
    // A new folder starts unfiltered (Phil, 2026-12-01), unless its
    // address carries a filter (a reload or a bookmark): set by the caller.
    filter = NO_FILTER;
    members = null;
    gridEl?.scrollTo(0, 0);
  }

  /** Go to an address inside the app, as a new entry in the history. Not
   *  `location.hash = ...`: that is a navigation, as a tapped link is, and
   *  a phone's browser may answer one with a full page load (Firefox on
   *  iOS did: the page went blank and came back between the grid and the
   *  photo). pushState only changes the address; it fires no hashchange,
   *  so the address is applied here. Back and Forward still fire one. */
  function goTo(hash: string) {
    if (hash === location.hash) return;
    // A photo opened by a tap is in the address without having been here.
    if (!onLayout) gridHash = location.hash || '#/';
    history.pushState(null, '', hash);
    void applyHash();
  }

  /** The app's own links (the top bar's name, the breadcrumbs) go the same
   *  way. A click meant for a new tab or window is left to the browser. */
  function followLink(e: MouseEvent) {
    if (e.defaultPrevented || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
    const href = (e.target as Element | null)?.closest?.('a[href^="#/"]')?.getAttribute('href');
    if (!href) return;
    e.preventDefault();
    layouts.sizing = null;
    // Editing a file of its own (openLaunched), the address is already home's.
    if (href === location.hash && editing !== null) closeEdit();
    goTo(href);
  }

  async function applyHash() {
    const page = location.hash.match(/^#\/layout\/(\d+)$/);
    layouts.sizing = null;
    if (slotOpen) await closeSlot(); // Back, out of a layout's photo
    onLayout = page !== null;
    void layouts.go(page ? Number(page[1]) : null);
    if (page) return;
    gridHash = location.hash || '#/';
    // A camera's card, which is no folder of the library's.
    void importing.go(location.hash.match(/^#\/card\/([\w.-]+)$/)?.[1] ?? null);
    const { f, all, p, q } = parseHash();
    if (f !== folderId || all !== below) {
      const seq = ++loadSeq;
      clearTimeout(slowTimer);
      streaming?.abort();
      streaming = null;
      if (f === null) {
        showFolder(null, [], null);
      } else {
        slowTimer = setTimeout(() => {
          if (seq === loadSeq) showFolder(f, [], null, true, all);
        }, SLOW_MS);
        try {
          if (all) await openBelow(f, seq);
          else {
            const [list, level] = await Promise.all([
              getPhotos(f, order),
              getFolder(f).catch(() => null), // gone: the grid says so
            ]);
            if (seq !== loadSeq) return;
            showFolder(f, list, level);
            // What is known shows at once; what changed in place follows.
            if (level) lookInto(f).then(pollSoon, () => {});
          }
        } catch (e) {
          if (seq !== loadSeq || (e instanceof DOMException && e.name === 'AbortError')) return;
          showFolder(f, [], null, false, all);
          error = String(e);
        } finally {
          if (seq === loadSeq) clearTimeout(slowTimer);
        }
        if (seq !== loadSeq) return;
      }
      if (q) setFilter(fromQuery(q), false);
    } else if (toQuery(fromQuery(q)) !== toQuery(filter)) {
      setFilter(fromQuery(q), false); // Back or Forward across a filter change
    }
    if (p === null) {
      if (loupe !== null) viewing = null; // the strip's photos, shown over it
      pushedPhoto = false;
      // Back (the phone's gesture) out of the loupe: a fresh grid, as X.
      if (loupe !== null && byTouch()) clearRing();
    }
    const i = p === null ? -1 : cellWith(p);
    loupe = i >= 0 ? i : null;
    if (loupe !== null) cursor = loupe;
  }

  /** Open "All photos below" a folder (D-39): its first chunk replaces the
   *  page (no flash, as for a folder), the rest join the grid as they
   *  arrive. Hundreds of thousands of photos take a second or two. */
  async function openBelow(f: number, seq: number) {
    const level = await getFolder(f).catch(() => null);
    if (seq !== loadSeq) return;
    const ac = new AbortController();
    streaming = ac;
    let first = true;
    await streamBelow(
      f,
      (chunk) => {
        if (seq !== loadSeq) return ac.abort();
        if (first) {
          first = false;
          clearTimeout(slowTimer);
          showFolder(f, chunk, level, false, true);
          return;
        }
        photos.push(...chunk);
        strip.meet(photos);
        // Under a filter, new arrivals that match join it.
        if (members) {
          const keep = members;
          members = new Set([...keep, ...chunk.filter((ph) => matches(ph, filter, judge)).map((ph) => ph.id)]);
        }
      },
      ac.signal,
      order,
    );
    if (seq === loadSeq && first) showFolder(f, [], level, false, true); // nothing below
    if (streaming === ac) streaming = null;
  }

  /** Fetch the open folder and its subfolders. */
  async function loadCurrent(f: number) {
    try {
      const level = await getFolder(f);
      if (folderId === f) current = level;
    } catch {
      if (folderId === f) current = null; // gone since; the grid says so
    }
  }

  /** Fetch a folder's subfolders for the tree. */
  async function loadLevel(id: number) {
    try {
      const level = await getFolder(id);
      levels = new Map(levels).set(id, byName(level.children));
    } catch {
      // Gone since it was shown: close it.
      const open = new Set(treeOpen);
      open.delete(id);
      treeOpen = open;
    }
  }

  /** Open or close a folder in the tree, fetching its subfolders the
   *  first time. */
  function toggleFolder(id: number) {
    const open = new Set(treeOpen);
    if (open.has(id)) {
      open.delete(id);
    } else {
      open.add(id);
      if (!levels.has(id)) loadLevel(id);
    }
    treeOpen = open;
  }

  /** Fetch the root and every open folder again; drop closed ones. */
  async function reloadTree() {
    const top = await getRootFolder();
    const first = root === null;
    root = top.folder;
    // Open folders keep their lists until refetched below; the root's is new.
    const kept = new Map<number, Folder[]>();
    for (const [id, list] of levels) if (treeOpen.has(id)) kept.set(id, list);
    kept.set(top.folder.id, byName(top.children));
    levels = kept;
    if (first) treeOpen = new Set([...treeOpen, top.folder.id]); // the root starts open
    await Promise.all([...treeOpen].filter((id) => id !== top.folder.id).map(loadLevel));
  }

  function openFolder(id: number) {
    goTo(`#/f/${id}`);
  }

  /** All photos (0.11.0): every photo below the library's root in one
   *  grid. `keepFilter`: carry the filter there (a search that found
   *  nothing in a folder, tried on everything). */
  function openAll(keepFilter = false) {
    if (!root) return;
    const q = keepFilter ? toQuery(filter) : '';
    goTo(`#/f/${root.id}/all${q ? `?${q}` : ''}`);
  }

  function openPhoto(i: number) {
    // A closed burst opens into compare, to choose among its frames.
    const b = bursted.burstOf.get(shown[i].id);
    if (b && !b.open) {
      cursor = i;
      compare = { list: b.frames, start: 0, fromGrid: true };
      return;
    }
    void showLoupe(shown[i]);
  }

  // Opening the loupe waits for its sharp picture (Phil, 2026-12-04: "it
  // should load first"), so it opens finished instead of showing the
  // small grid picture and then swapping. The cell sinks meanwhile. A slow
  // network gets OPEN_WAIT_MS, then the loupe opens anyway and sharpens
  // as before. A second tap meanwhile wins.
  const OPEN_WAIT_MS = 1200;
  let opening = $state<number | null>(null); // the cell waiting to open
  let openSeq = 0;

  /** Resolve once `url` is decoded and ready to draw, or after `ms`. */
  function ready(url: string, ms: number): Promise<void> {
    const img = new Image();
    img.src = url;
    const done = img.decode().catch(() => {}); // a broken image opens too
    return Promise.race([done, new Promise<void>((r) => setTimeout(r, ms))]);
  }

  async function showLoupe(photo: Photo) {
    const seq = ++openSeq;
    opening = shown.indexOf(photo);
    await ready(thumbUrl(photo, 'p'), OPEN_WAIT_MS);
    if (seq !== openSeq) return;
    opening = null;
    const i = shown.indexOf(photo);
    if (i < 0) return; // gone from the grid meanwhile
    pushedPhoto = true;
    cursor = i;
    // The loupe shows on this very frame; the address follows, and finds
    // the loupe already there.
    loupe = i;
    goTo(hashFor(photo.id));
  }

  // A decision in the loupe that moves on waits a beat first (HOLD_MS), so
  // the stamp is seen landing on the photo it belongs to (D-31). Anything
  // else that moves (a key, a swipe, another decision) cancels or finishes
  // that wait, so a quick second press never lands on the old photo.
  const HOLD_MS = 180; // Phil's tuning, 2026-12-01
  let pendingTo: number | null = null;
  let pendingTimer: ReturnType<typeof setTimeout> | undefined;
  function flushMove() {
    if (pendingTo === null) return;
    const to = pendingTo;
    if (viewing) viewTo(to);
    else movePhoto(to);
  }
  function moveSoon(to: number, patch: DecisionPatch) {
    const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    pendingTo = to;
    clearTimeout(pendingTimer);
    pendingTimer = setTimeout(flushMove, stampFor(patch) && !still ? HOLD_MS : 0);
  }

  function movePhoto(i: number) {
    clearTimeout(pendingTimer);
    pendingTo = null;
    history.replaceState(null, '', hashFor(shown[i].id));
    loupe = i;
    cursor = i;
  }

  /** Set the filter: recompute who shows, keep the highlight on the same
   *  photo if it still shows, and (unless the address is the source)
   *  update the address. Setting the same filter again is the Refresh. */
  async function setFilter(f: Filter, updateAddress = true) {
    // A keyword: learn which photos have it first (again on a Refresh, as
    // keywords may have changed since).
    const seq = ++taggedSeq;
    if (f.keyword) {
      try {
        const ids = new Set(await keywordPhotos(f.keyword));
        if (seq !== taggedSeq) return; // another filter was set meanwhile
        tagged = ids;
      } catch (e) {
        refused('Not searched', e);
        return;
      }
    } else tagged = null;
    // Words: which photos in view match them, from the server.
    const wordsSeq = ++foundSeq;
    const words = f.text?.trim();
    if (words && folderId !== null) {
      try {
        const ids = new Set(await searchPhotos(words, folderId, below));
        if (wordsSeq !== foundSeq || seq !== taggedSeq) return; // set again meanwhile
        found = ids;
      } catch (e) {
        refused('Not searched', e);
        return;
      }
    } else found = null;
    const currentId = cursor !== null ? (shown[cursor]?.id ?? null) : null;
    filter = f;
    members = isActive(f) ? new Set(photos.filter((p) => matches(p, f, judge)).map((p) => p.id)) : null;
    const i = currentId === null ? -1 : cellWith(currentId);
    cursor = i >= 0 ? i : null;
    ring = keepShown(ring, shownIds());
    if (cursor === null) gridEl?.scrollTo(0, 0);
    if (updateAddress) history.replaceState(null, '', hashFor(null));
  }

  // --- culling -------------------------------------------------------------

  /** Change a photo's decision at once on screen, then save it. On failure
   *  the old values come back and the error shows. */
  /** `auto`: whether auto-advance applies (not in compare, which moves
   *  on by its own keys). */
  async function decide(i: number, patch: DecisionPatch, advance: boolean, auto = true) {
    const photo = shown[i];
    const next = i + 1 < shown.length ? i + 1 : null;
    // Shift advances once; auto-advance always does. In the loupe that
    // shows the next photo; in the grid it moves the highlight.
    if ((advance || (auto && settings.auto_advance)) && next !== null) {
      if (loupe !== null) moveSoon(next, patch);
      else {
        cursor = next;
        if (!touchUI) ring = new Set([shown[next].id]);
      }
    }
    // A stack is decided as one: every file gets the change (D-22).
    await change(photo, filesOf(photo), patch);
  }

  /** Decide every photo on the strip at once (D-51): one change, so one undo
   *  takes it back. No confirmation: they stay selected and their marks change
   *  at once, so a mistake shows. */
  function decideStrip(patch: DecisionPatch) {
    if (!strip.photos.length) return;
    return change(strip.photos[0].cell, strip.photos.flatMap((e) => e.files), patch);
  }

  /** Photos changed since the folder was opened: undo may have to reach one
   *  that is in another folder, and off the strip by now. */
  const touched = new Map<number, Photo>();
  const photoOf = (id: number): Photo | undefined => photos.find((p) => p.id === id) ?? strip.find(id) ?? touched.get(id);

  /** Decide a frame in compare: it may be folded into a closed burst, so
   *  not in the grid; its stack's files change with it. */
  function decideFrame(photo: Photo, patch: DecisionPatch) {
    return change(photo, stackFiles(photo), patch);
  }

  /** Apply `patch` to `files` (the photo and the rest of its stack or
   *  burst) at once on screen, then save. On failure the old values come
   *  back and the error shows. */
  async function change(photo: Photo, files: Photo[], patch: DecisionPatch) {
    const befores = files.map((f) => ({ id: f.id, before: { flag: f.flag, rating: f.rating, color: f.color } }));
    const before = befores.find((b) => b.id === photo.id)?.before ?? befores[0].before;
    for (const f of files) {
      Object.assign(f, patch);
      touched.set(f.id, f);
    }
    const others = befores.filter((b) => b.id !== photo.id);
    const step: UndoStep = { id: photo.id, before, also: others.length ? others : undefined };
    undoStack = remember(undoStack, step, photo);
    saving++;
    try {
      if (files.length === 1) Object.assign(files[0], await updatePhoto(files[0].id, patch));
      else {
        const saved = await updatePhotos(files.map((f) => ({ id: f.id, ...patch })));
        for (const d of saved) Object.assign(files.find((f) => f.id === d.id) ?? {}, d);
      }
    } catch (e) {
      for (const b of befores) Object.assign(files.find((f) => f.id === b.id)!, b.before);
      undoStack = undoStack.filter((s) => s !== step);
      refused('Not saved', e);
    } finally {
      saving--;
    }
  }

  /** photoRx: Turn (lib/cullturn.ts, Phil, 2026-12-19): a quarter turn
   *  saved into each photo's edit; one undo step puts every edit back.
   *  Turns wait for the one before, so two quick presses turn twice. */
  let turning: Promise<void> = Promise.resolve();
  /** `chosen`: of a RAW and JPEG shot, the file Edit opens. */
  function turnPhotos(chosen: Photo[], dir: 1 | -1) {
    const targets = chosen.filter(editable);
    sayLeftOut(chosen);
    if (!targets.length) return;
    const lead = targets[0];
    turning = turning.then(async () => {
      const done: { id: number; before: SavedEdit; edited: number | null }[] = [];
      saving++;
      try {
        // A few at a time: each is a read and a save.
        for (let i = 0; i < targets.length; i += 4) {
          const part = targets.slice(i, i + 4);
          const turned = await Promise.allSettled(part.map((p) => turnSaved(p.id, dir)));
          turned.forEach((t, k) => {
            if (t.status === 'fulfilled') {
              part[k].edited = t.value.edited;
              touched.set(part[k].id, part[k]);
              done.push({ id: part[k].id, ...t.value });
            } else refused('Not turned', t.reason);
          });
        }
      } finally {
        saving--;
      }
      keepCells();
      const before = { flag: lead.flag, rating: lead.rating, color: lead.color };
      undoStack = remember(undoStack, { id: lead.id, before, edits: done }, lead);
    });
  }

  /** Turn the selected photos (the select bar, and [ ] in the grid). */
  function turnSelected(dir: 1 | -1) {
    turnPhotos(selectedOnes(), dir);
  }

  /** The file each selected cell is edited by. */
  function selectedOnes(): Photo[] {
    return strip.on ? strip.photos.map((e) => e.one) : shown.filter((p) => ring.has(p.id)).map(toEdit);
  }

  // --- dupes (SPEC 3.10) ------------------------------------------------------
  //
  // A dupe is one more entry for a photo's file, made from how it is now, with an
  // edit and marks of its own from then on. In the grid it folds into its photo.

  /** Duplicate these, of a RAW and JPEG shot the file Edit opens. `stay`: the photo
   *  in view stays in view, rather than its new dupe. */
  async function duplicate(chosen: Photo[], stay = false) {
    const from = chosen.filter(editable);
    sayLeftOut(chosen);
    if (!from.length) return;
    const made: Photo[] = [];
    saving++;
    try {
      for (const p of from) {
        await settled(p.id); // its last change, if that is still on its way
        made.push({ ...(await makeDupe(p.id)), folder: p.folder });
      }
    } catch (e) {
      refused('Not duplicated', e);
    } finally {
      saving--;
    }
    if (!made.length) return;
    const here = new Set(photos.map((p) => p.id));
    const mine = made.filter((d) => here.has(d.dupe_of!));
    photos.push(...mine);
    if (members) members = new Set([...members, ...mine.map((d) => d.id)]);
    // Unfolded, so they are seen; and one made from an open photo is next to it.
    const at = loupe;
    openStacks = new Set([...openStacks, ...mine.map((d) => stacked.dupeIn.get(d.id)!.dupesKey)]);
    const i = mine.length ? cellWith(mine[0].id) : -1;
    // Then its name says it; a notice would lie over the keys.
    if (!stay && at !== null && loupe === at && !viewing && i >= 0) movePhoto(i);
    else delivery.tell(made.length === 1 ? made[0].name : `${made.length} dupes`, 'Duplicated, with an edit of its own');
  }

  /** The grid's right click. On a selected photo it is for all that are selected. */
  let menu = $state.raw<{ i: number; x: number; y: number } | null>(null);
  const menuItems = $derived.by((): MenuItem[] => {
    const p = menu && shown[menu.i];
    if (!p) return [];
    const on = selected.has(p.id) ? selectedOnes() : [toEdit(p)];
    return [{ name: on.length > 1 ? `Duplicate ${on.length} photos` : 'Duplicate', Icon: Copy, run: () => void duplicate(on) }];
  });

  /** Edit's Export: a dupe of the photo as it is edited now, which stays open. */
  async function dupeEdited(p: Photo) {
    await editApp.flush();
    if (editApp.notSaving) return; // it said so; a dupe would start from an older edit
    await duplicate([p], true);
  }

  /** What the bottom bar says of a dupe. */
  const dupeInfo = $derived.by(() => {
    const p = infoPhoto;
    if (!p || p.dupe_of == null) return null;
    const of = photos.find((o) => o.id === p.dupe_of)?.name ?? p.name.replace(/-dupe_\d+(?=\.[^.]*$|$)/, '');
    return { of, remove: () => void dropDupe(p) };
  });

  async function dropDupe(p: Photo) {
    flushMove();
    try {
      await settled(p.id);
      await removeDupe(p.id);
    } catch (e) {
      refused('Dupe not removed', e);
      return;
    }
    const open = loupe !== null && shown[loupe]?.id === p.id;
    if (viewing) takeOff(new Set(viewing.list.filter((e) => e.one.id === p.id).map(keyOf)));
    strip.drop([p]);
    undoStack = undoStack.filter((s) => s.id !== p.id).map((s) => ({ ...s, also: s.also?.filter((o) => o.id !== p.id) }));
    photos = photos.filter((o) => o.id !== p.id);
    ring = keepShown(ring, shownIds());
    // Back to the photo it was of, which is where it was made.
    const i = cellWith(p.dupe_of);
    if (open) {
      if (i >= 0) movePhoto(i);
      else closePhoto();
    } else if (loupe !== null) loupe = Math.min(loupe, shown.length - 1);
    else cursor = i >= 0 ? i : null;
    void layouts.edited();
  }

  /** Undo the last change (D-32): go back to that photo (in the loupe it
   *  slides back; in the grid the highlight moves) and restore what it was.
   *  Returns whether there was anything to undo. */
  function undo(): boolean {
    const step = undoStack.at(-1);
    if (!step) return false;
    undoStack = undoStack.slice(0, -1);
    const target = photos.find((p) => p.id === step.id);
    const i = target ? cellOf(target) : null;
    const seen = viewing ? viewing.list.findIndex((e) => e.files.some((f) => f.id === step.id)) : -1;
    if (viewing) {
      if (seen >= 0) {
        if (viewing.many.size && !viewing.many.has(keyOf(viewing.list[seen]))) viewing = { ...viewing, many: new Set() };
        viewTo(seen);
      }
    } else if (i !== null && compare === null) {
      if (loupe !== null) movePhoto(i);
      else {
        cursor = i;
        if (!strip.on && !touchUI) ring = new Set([shown[i].id]);
      }
    }
    // A keyword put on or taken off a selection: the opposite, to just
    // the photos it changed.
    if (step.keyword) {
      const k = step.keyword;
      saving++;
      updatePhotos(k.ids.map((id) => ({ id, ...(k.added ? { keywords_remove: [k.path] } : { keywords_add: [k.path] }) })))
        .then(() => {
          forgetDetails(k.ids);
          void keywordLibrary.refresh();
        })
        .catch((e) => {
          undoStack = [...undoStack, step];
          refused('Not undone', e);
        })
        .finally(() => saving--);
      return true;
    }
    // photoRx: turned photos: each edit back as it was.
    if (step.edits) {
      const edits = step.edits;
      saving++;
      turning = turning
        .then(() =>
          Promise.allSettled(
            edits.map(async (e) => {
              const stamp = await restoreEdit(e.id, e.before, e.edited);
              const p = photoOf(e.id);
              if (p) p.edited = stamp;
            }),
          ),
        )
        .then((done) => {
          keepCells();
          // Edited since the turn (409): that edit stays, and asking again
          // would not change it. Anything else can be undone once more.
          const again = edits.filter((_, i) => {
            const d = done[i];
            return d.status === 'rejected' && d.reason?.status !== 409;
          });
          if (again.length) undoStack = [...undoStack, { ...step, edits: again }];
          const why = done.find((d) => d.status === 'rejected')?.reason;
          if (why) delivery.say('Not undone', why.status === 409 ? 'The photo was edited since the turn. That edit is kept.' : String(why.message ?? why));
        })
        .finally(() => saving--);
      return true;
    }
    // The photo, and the other files of its stack if it was one; any may
    // have gone from the folder since.
    const all = [{ id: step.id, before: step.before }, ...(step.also ?? [])]
      .map((c) => ({ ...c, photo: photoOf(c.id) }))
      .filter((c): c is typeof c & { photo: Photo } => c.photo !== undefined);
    if (!all.length) return true; // nothing left to restore
    const now = all.map((c) => ({ flag: c.photo.flag, rating: c.photo.rating, color: c.photo.color }));
    for (const c of all) Object.assign(c.photo, c.before);
    saving++;
    const save =
      all.length === 1
        ? updatePhoto(all[0].id, all[0].before).then((d) => [d])
        : updatePhotos(all.map((c) => ({ id: c.id, ...c.before })));
    save
      .then((saved) => {
        for (const d of saved) Object.assign(all.find((c) => c.id === d.id)?.photo ?? {}, d);
      })
      .catch((e) => {
        all.forEach((c, k) => Object.assign(c.photo, now[k]));
        undoStack = [...undoStack, step];
        refused('Not undone', e);
      })
      .finally(() => saving--);
    return true;
  }

  function closePhoto() {
    clearTimeout(pendingTimer);
    pendingTo = null;
    // Back in the grid, the photo last shown is the one selected (so Edit
    // works on it), unless several were selected before.
    if (loupe !== null && shown[loupe]) {
      cursor = loupe;
      if (byTouch() && !info) clearRing();
      else if (!strip.on) ring = new Set([shown[loupe].id]);
    }
    if (pushedPhoto) history.back();
    else history.replaceState(null, '', hashFor(null));
    pushedPhoto = false;
    loupe = null;
  }

  // --- keyboard culling in the grid ----------------------------------------
  //
  // Arrow keys (and Home / End) move the selection; the culling keys act
  // on every selected photo; Space or Enter opens the anchor; Escape
  // deselects (D-51). The loupe has its own keys, so this only runs while
  // it is closed.

  function onGridKey(e: KeyboardEvent) {
    // A key another view already handled (Escape that closed the editor
    // reaches here once it has gone): not the grid's.
    if (e.defaultPrevented || onLayout) return;
    // / opens Find with the cursor in its field (0.11.0), even when the
    // filter shows nothing.
    if (e.key === '/' && !e.ctrlKey && !e.metaKey && !e.altKey && loupe === null && !viewing && editing === null && photos.length) {
      const t = e.target as HTMLElement | null;
      if (!document.querySelector('dialog[open]') && !t?.closest('input, textarea, select')) {
        e.preventDefault();
        findSheet?.show();
        return;
      }
    }
    if (loupe !== null || viewing || editing !== null) return;
    if (e.key === 'Escape' && strip.on && (folderId !== null || layouts.adding) && !document.querySelector('dialog[open]') && !(e.target as HTMLElement | null)?.closest('input, textarea, select')) {
      if (stripBar?.letGo()) return;
      if (layouts.adding) stopAdding();
      else toggleStrip();
      return;
    }
    if (folderId === null || !shown.length) return;
    // Ctrl+Z (Cmd+Z): undo, unless a dialog or a text field has it.
    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && e.code === 'KeyZ') {
      const target = e.target as HTMLElement | null;
      if (document.querySelector('dialog[open]') || target?.closest('input, textarea')) return;
      e.preventDefault();
      undo();
      return;
    }
    // Ctrl+A (Cmd+A): select every photo shown (0.11.0).
    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey && e.code === 'KeyA') {
      const target = e.target as HTMLElement | null;
      if (document.querySelector('dialog[open]') || target?.closest('input, textarea')) return;
      e.preventDefault();
      selectAll();
      return;
    }
    // Ctrl+D (Cmd+D): duplicate what is selected, rather than a bookmark.
    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey && e.code === 'KeyD') {
      const target = e.target as HTMLElement | null;
      if (document.querySelector('dialog[open]') || target?.closest('input, textarea')) return;
      e.preventDefault();
      if (!e.repeat) void duplicate(selectedOnes());
      return;
    }
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    // Not while a dialog is open, or while typing.
    if (document.querySelector('dialog[open]')) return;
    const t = e.target as HTMLElement | null;
    if (t?.closest('input, textarea, select')) return;

    // The arrow keys move the selection, as in Finder (D-51); with Shift
    // they grow it from where it began (0.11.0).
    const moved = moveCursor(e.key, cursor, shown.length, gridColumns, gridFirstVisible);
    if (moved !== null) {
      e.preventDefault();
      if (e.shiftKey && cursor !== null) {
        if (shiftFrom === null) [shiftFrom, shiftBase] = [cursor, new Set(onStrip)];
        select(sweep(shownIds(), shiftBase, shiftFrom, moved));
      } else {
        shiftFrom = null;
        if (!strip.on) ring = new Set([shown[moved].id]);
      }
      cursor = moved;
      keyed = true;
      return;
    }
    if (e.key === 'Escape') {
      if (info) toggleInfo();
      else clearRing();
      return;
    }
    if (e.code === 'KeyI' || e.code === 'KeyK') {
      // The bottom bar, as in the photo view.
      e.preventDefault();
      if (e.repeat) return;
      if (e.code === 'KeyI') toggleInfo();
      else infoKeywords();
      return;
    }
    // With the strip out Space puts the photo at the cursor on it, or takes it off.
    if (strip.on && e.key === ' ' && cursor !== null && !t?.closest('button:not(.cell), a')) {
      e.preventDefault();
      t?.blur(); // the cell clicked before: its own Space opens it
      const p = shown[cursor];
      if (p) onStrip.has(p.id) ? strip.drop(filesOf(p)) : strip.add([asCell(p)]);
      return;
    }
    const lead = strip.on ? strip.photos[0]?.cell : cursor !== null && ring.size ? shown[cursor] : undefined;
    if (!lead) return;
    const cull = keyAction(e.code, e.shiftKey, lead);
    if (cull) {
      e.preventDefault();
      if (e.repeat) return;
      // One photo moves on (auto-advance, Shift); the strip's stay selected.
      if (strip.on) void decideStrip(cull.patch);
      else if (cursor !== null) decide(cursor, cull.patch, cull.advance);
    } else if (e.code === 'KeyE' && !e.shiftKey) {
      e.preventDefault();
      if (!e.repeat) editSelection();
    } else if (e.code === 'BracketRight' || e.code === 'BracketLeft') {
      // photoRx: ] turns the selection right, [ left.
      e.preventDefault();
      if (!e.repeat) turnSelected(e.code === 'BracketRight' ? 1 : -1);
    } else if (e.key === 'Enter' || e.key === ' ') {
      // A focused button (Tab) handles its own Enter / Space.
      if (t?.closest('button, a') || cursor === null) return;
      e.preventDefault();
      openPhoto(cursor);
    }
  }

  // --- live updates --------------------------------------------------------
  //
  // The server watches the library and rescans on its own (SPEC 3.4). The
  // page asks for the status every few seconds while it is visible; when
  // the change counter has moved, it reloads the folder list and the open
  // folder. Polling a tiny JSON is simpler than a push channel and costs
  // nothing noticeable at this scale.

  const POLL_MS = 5000;
  const POLL_SCANNING_MS = 1000;

  async function refresh() {
    const s = await getStatus();
    serverVersion = s.version;
    libraryName = s.library;
    scan = s.scan;
    lastScan = s.last_scan;
    photosFound = s.photos;
    renamed = s.renamed;
    restoring = s.restoring;
    if (JSON.stringify(away) !== JSON.stringify(s.away)) away = s.away;
    if (!away) addLibrary?.driveBack();
    // The tree changes with either counter; a folder's photos only with
    // `generation` (a scan writes each folder's photos together).
    const treeKey = `${s.generation}/${s.tree_generation}`;
    if (treeKey !== treeSeen) {
      treeSeen = treeKey;
      await reloadTree();
      foldersLoaded = true;
      if (folderId !== null) await loadCurrent(folderId);
    }
    if (s.generation !== generation && saving === 0) {
      generation = s.generation;
      if (folderId !== null) await reloadPhotos();
    }
  }

  /** Change the grid's order: saved as a setting (it follows you between
   *  devices), then the open folder is fetched again in the new order. */
  async function setOrder(next: Order) {
    if (next === settings.order) return;
    const before = settings.order;
    settings = { ...settings, order: next };
    try {
      settings = (await updateSettings({ order: next })).settings;
    } catch {
      settings = { ...settings, order: before };
      return;
    }
    await reloadPhotos();
  }

  /** Fetch the open folder again, keeping the loupe on the same photo.
   *  If that photo is gone, the loupe stays at the same position. */
  async function reloadPhotos() {
    const f = folderId;
    if (f === null) return;
    const openId = cursor !== null ? shown[cursor]?.id : null;
    const all = below;
    if (all && streaming) return; // still arriving; it is current already
    const fresh = all ? await getBelow(f, order) : await getPhotos(f, order);
    if (folderId !== f || below !== all) return; // the view changed while loading
    // Under a filter: keep who was showing, and add new photos that match.
    if (members) {
      const keep = members;
      members = new Set(fresh.filter((p) => keep.has(p.id) || matches(p, filter, judge)).map((p) => p.id));
    }
    photos = fresh;
    strip.meet(photos);
    ring = keepShown(ring, shownIds());
    if (cursor !== null) {
      const i = cellWith(openId);
      cursor = i >= 0 ? i : shown.length ? Math.min(cursor, shown.length - 1) : null;
    }
    if (loupe !== null) {
      const i = cellWith(openId);
      if (i >= 0) movePhoto(i);
      else if (shown.length) movePhoto(Math.min(loupe, shown.length - 1));
      else closePhoto();
    }
  }

  /** An import under way: "120 of 916". */
  const copying = $derived(
    importing.running && importing.job
      ? `${(importing.job.copied + importing.job.skipped).toLocaleString()} of ${importing.job.total.toLocaleString()}`
      : null,
  );
  // How an import went is said once it is over: at once if something went
  // wrong; else when no photo is open to be covered by it.
  $effect(() => {
    if (importing.untold && (importing.trouble || (loupe === null && !viewing && editing === null))) importing.tell();
  });

  let timer: ReturnType<typeof setTimeout> | undefined;
  /** Leave a card's page once it is unmounted. */
  async function ejectOpen() {
    if (importing.open && (await importing.eject(importing.open))) goTo('#/');
  }

  function poll() {
    clearTimeout(timer);
    if (document.visibilityState !== 'visible') return; // resumes on return
    importing.look().catch(() => {
      /* no word on cards this time */
    });
    refresh()
      .catch(() => {
        /* the server may be restarting; try again next time */
      })
      .finally(() => {
        timer = setTimeout(poll, pollIn());
      });
  }
  /** Closely while something is coming in. */
  const pollIn = () => (scanning || importing.running ? POLL_SCANNING_MS : POLL_MS);
  /** Ask soon: something was just asked of the server. */
  function pollSoon() {
    clearTimeout(timer);
    timer = setTimeout(poll, 300);
  }

  function startScan(what: 'quick' | 'here' | 'full') {
    const asked = what === 'here' ? rescan('full', folderId) : rescan(what);
    asked.then(pollSoon, () => {});
  }

  /** Back at the page: changes made elsewhere meanwhile are looked for, if
   *  it has been a while (the server decides). */
  function back() {
    if (document.visibilityState === 'visible') cameBack().catch(() => {});
  }

  onMount(() => {
    getSettings()
      .then((v) => {
        settings = v.settings;
        // Run by the desktop app: photoRx saves downloads itself (D-74).
        delivery.desktop = v.downloads !== null;
        libraries.take(v.library);
        // No library to show: ask for one.
        if (v.library.state !== 'open') addLibrary?.show(v.library);
      })
      .catch(() => {
        /* defaults until the next load */
      });
    importing.look().catch(() => {});
    void layouts.refresh();
    refresh()
      .then(applyHash)
      // After the grid, so a project in the library opens where it is.
      .then(openLaunched)
      .catch((e) => (error = String(e)))
      .finally(() => (timer = setTimeout(poll, pollIn())));
    back();
    window.addEventListener('focus', back);
    document.addEventListener('visibilitychange', back);
    window.addEventListener('hashchange', applyHash);
    document.addEventListener('click', followLink);
    window.addEventListener('photorx-launch', openLaunched);
    document.addEventListener('visibilitychange', poll);
    // An edit's last change waits a moment before it is saved: not when the
    // page goes away (a phone may never come back to it), and a page that
    // still holds one the server does not have asks before it closes.
    const leaving = () => {
      void editStore.flush();
      void layouts.flush();
    };
    const asks = (e: BeforeUnloadEvent) => {
      leaving();
      if (anyUnsaved()) e.preventDefault();
    };
    document.addEventListener('visibilitychange', leaving);
    window.addEventListener('pagehide', leaving);
    window.addEventListener('beforeunload', asks);
    // A save that fails after its photo was left has no editor to say so.
    editStore.ontrouble = (name, why) => delivery.say(name, why);
    editStore.onlay = () => void layPhoto();
    return () => {
      document.removeEventListener('visibilitychange', leaving);
      window.removeEventListener('pagehide', leaving);
      window.removeEventListener('beforeunload', asks);
      editStore.ontrouble = null;
      editStore.onlay = null;
      window.removeEventListener('photorx-launch', openLaunched);
      clearTimeout(timer);
      window.removeEventListener('hashchange', applyHash);
      document.removeEventListener('click', followLink);
      document.removeEventListener('visibilitychange', poll);
      window.removeEventListener('focus', back);
      document.removeEventListener('visibilitychange', back);
    };
  });
</script>

<!-- The header while the strip is out (D-51), the first row of the filter deck:
     how many, and what is in view put on it or taken off. -->
{#snippet selectHead()}
  <div class="selecthead">
    {#if layouts.adding}
      <button class="raised glow lit to-layout" onclick={stopAdding} title="Back to the layout, adding nothing (Escape)"><ChevronLeft size={20} strokeWidth={2.25} />To layout</button>
      <span class="count into">Add{strip.list.length ? ` ${strip.list.length.toLocaleString()}` : ''} to ‘{layouts.adding.name}’</span>
    {:else}
      <button class={['leave', { lit: !strip.list.length }]} onclick={toggleStrip} title="Stop selecting (Escape). The strip keeps them" aria-label="Stop selecting"><X size={22} strokeWidth={1.75} /></button>
      <span class="count">{strip.list.length.toLocaleString()} selected</span>
      <button class="all" disabled={noneSelected} onclick={selectNone} title="Take what is shown here off">None</button>
      <button class="all" disabled={allSelected} onclick={selectAll} title="Everything shown here (Ctrl+A)">All</button>
    {/if}
  </div>
{/snippet}

<!-- The same where there is no filter deck to be on: among the folders, the way
     back to the layout stays. -->
{#snippet loneHead()}
  <div class="lone deck">{@render selectHead()}</div>
{/snippet}

{#snippet filters()}
  <FilterBar
    {filter}
    {stale}
    bind:height={filterHeight}
    cell={gridSize.cell}
    oncell={setCell}
    {order}
    onorder={setOrder}
    onchange={(f) => setFilter(f)}
    onrefresh={() => setFilter(filter)}
    onkeywords={() => keywordList?.show()}
    onfind={() => findSheet?.show()}
    selectedCount={strip.on || infoRing ? 0 : ring.size}
    off={!photos.length}
    head={strip.on ? selectHead : undefined}
    onclearselection={clearRing}
  />
{/snippet}

<div
  class="app"
  class:has-folder={folderId !== null || importing.open !== null}
  class:resizing
  style:--foot="{infoShown ? infoSettled : 0}px"
  style:--folders-w="{foldersW}px"
>
  <TopBar
    {crumbs}
    onback={leavePhoto}
    count={onLayout || viewing || layouts.sizing ? 0 : lead && loupe === null ? lead.length + shown.length : importing.open !== null ? importing.cells.length : shown.length}
    unit={!lead ? 'photos' : filter.edited || filter.dupes ? 'shown' : lead.length === 1 ? 'layout' : 'layouts'}
    total={onLayout || viewing || layouts.sizing || lead ? null : members ? bursted.cells.length : null}
    onclear={isActive(filter) && folderId !== null && !onLayout && !viewing && !layouts.sizing && loupe === null && editing === null && !compare && importing.open === null ? () => void setFilter(NO_FILTER) : undefined}
    away={onLayout || importing.open !== null || folderId !== null || editing !== null}
    version={serverVersion}
    scan={{
      scan,
      last: lastScan,
      copying,
      here: folderId !== null && folderId !== root?.id,
      onscan: startScan,
      onstop: () => stopScan().then(pollSoon, () => {}),
      onimport: () => (importing.window = 'copy'),
    }}
    onsettings={() => settingsDialog?.show()}
    action={layouts.sizing
      ? { ways: noWays }
      : slotOpen && !editApp.maskTarget && !editApp.collage
      ? { kind: 'done', enabled: true, title: 'Back to the layout', run: closeSlot }
      : onLayout && !slotOpen
      ? { kind: 'export', enabled: !!layouts.open, title: 'Export the layout', run: () => (layouts.exporting = true) }
      : (editing !== null || slotOpen) && (editApp.maskTarget || editApp.collage)
      ? { kind: 'done', enabled: true, title: 'Done (Enter)', run: endMask }
      : editing !== null
      ? {
          // glitchRx's export sheet (D-53), off while one runs.
          kind: 'export',
          enabled: !editApp.exportRun,
          title: 'Export the edited photo',
          run: showExport,
        }
      : importing.open !== null
      ? {
          kind: 'import',
          enabled: !!importing.photos?.read && !importing.photos.read_only && (importing.running || importing.chosen.length > 0 || importing.videos.length > 0),
          title: importing.running ? 'The import under way' : 'Import the chosen photos',
          run: () => (importing.window = importing.running ? 'copy' : 'folder'),
        }
      : layouts.adding && loupe === null
      ? { ways: noWays }
      : { ways }}
    film={(onLayout ? layouts.open && !slotOpen : editing === null && importing.open === null && !layouts.sizing && (viewing || filmed)) ? filmKey : undefined}
    tools={layouts.sizing ? noKeys : slotOpen ? editKeys : onLayout ? layoutKeys : editing !== null ? editKeys : loupe !== null || viewing ? photoKeys : null}
    over={(loupe !== null || !!viewing) && editing === null && !compare}
    covered={!!layouts.sizing}
    bind:tabEdge
  />

  {#snippet noKeys()}{/snippet}
  {#snippet editKeys()}<EditKeys />{/snippet}
  {#snippet filmKey()}
    <!-- A layout has a strip of its own. -->
    {const on = $derived(onLayout ? layouts.film : viewing ? viewing.film : strip.on && loupe === null)}
    {const n = $derived(onLayout ? layouts.slots.length : viewing ? viewing.list.length : strip.list.length)}
    <FilmKey {n} {on} says={on ? 'Hide the strip' : 'Show the strip'} onclick={onLayout ? layouts.toggleFilm : toggleFilm} />
  {/snippet}
  {#snippet layoutKeys()}<LayoutKeys />{/snippet}
  {#snippet photoKeys()}
    {#if madeFrom}
      <button class="icon-btn flat" title="Edit layout" aria-label="Edit layout" onclick={() => madeFrom && goTo(layoutHash(madeFrom.id))}><LayoutTemplate size={20} strokeWidth={1.75} /></button>
    {/if}
    <button
      class="icon-btn flat"
      disabled={viewed ? frames.indexOf(viewed) + 1 >= frames.length : loupe === null || loupe + 1 >= shown.length}
      aria-label="Compare with the next (C)"
      title="Compare with the next (C)"
      onclick={compareNext}
    >
      <Columns2 size={20} strokeWidth={1.75} />
    </button>
  {/snippet}

  <aside class="folders">
    {#if layouts.adding && folderId === null}{@render loneHead()}{/if}
    <div class="list" bind:this={listEl}>
    {#if firstScan}<FirstScan library={libraryName} photos={photosFound} />{/if}
    {#if root && (root.total > 0 || importing.cards.length)}
      <FolderTree
        {root}
        {levels}
        open={treeOpen}
        {libraryName}
        selected={folderId}
        onselect={(id) => {
          // Already there, with its subfolders closed since: open them again.
          if (id === folderId && folder?.subfolders && !treeOpen.has(id)) toggleFolder(id);
          openFolder(id);
        }}
        ontoggle={toggleFolder}
        onexclude={(f) => excludeDialog?.show(f)}
        {allOpen}
        onall={() => openAll()}
        cards={importing.cards}
        card={importing.open}
        {copying}
        oncard={(id) => {
          goTo(`#/card/${id}`);
          if (importing.running) importing.window = 'copy';
        }}
      />
    {:else if firstScan}
      <!-- The card says it. -->
    {:else if scanning}
      <Empty Icon={Images}>Indexing the library</Empty>
    {:else if foldersLoaded}
      <Empty Icon={Images}>No photos found.</Empty>
    {/if}
    </div>
    <div class="divider">
      <Splitter panel={FOLDERS} edge="right" label="Folder list width" bind:width={foldersW} bind:held={resizing} />
    </div>
  </aside>

  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions (Escape clears by key) -->
  <main class="stage" onpointerdown={stageDown} onclick={stageClick}>
    {#if rowsApart}{@render filters()}{:else if layouts.adding && !filterRows}{@render loneHead()}{/if}
    <div class="scroller" bind:this={gridEl}>
      {#if importing.open !== null}
        <CardView oneject={ejectOpen} />
      {:else if error}
        <Empty Icon={TriangleAlert}>{error}</Empty>
      {:else if folderId === null}
        <Empty Icon={FolderOpen}>Choose a folder.</Empty>
      {:else}
        {#if subfolders.length}
          <Subfolders
            id={folder?.id ?? 0}
            bind:height={subfoldersHeight}
            nodes={subfolders}
            total={folder?.total ?? 0}
            onselect={openFolder}
            onall={() => goTo(`#/f/${folderId}/all`)}
          />
        {/if}
        {#if filterRows && !rowsApart}{@render filters()}{/if}
        {#if shown.length || lead}
          <Grid
            photos={shown}
            away={away !== null}
            mismatchOf={(p) => (members ? mismatch(p, filter, judge) : null)}
            topInset={rowsApart ? 0 : filterHeight}
            above={subfolders.length ? subfoldersHeight : 0}
            scroller={gridEl}
            current={cursor}
            {selected}
            marked={strip.on && keyed}
            under={layoutsUnder}
            anyUnder={unfolded.size > 0}
            onunder={unfold}
            onlayout={tapLayout}
            layoutsOn={strip.on ? strip.layoutIds : undefined}
            {lead}
            onnew={layouts.adding ? undefined : () => (strip.on ? layOut(...forLayout()) : layOut([]))}
            labels={settings.labels}
            {groupOf}
            {dupesOf}
            ontoggle={toggleGroup}
            cell={gridSize.cell}
            oncell={setCell}
            bind:columns={gridColumns}
            bind:firstVisible={gridFirstVisible}
            onopen={openPhoto}
            {onchoose}
            {onhold}
            onmenu={(i, x, y) => (menu = { i, x, y })}
            {onsweep}
            selecting={strip.on}
            {opening}
          />
        {:else if photos.length}
          <Empty Icon={Images} action={allOpen ? undefined : { name: 'Search all photos', act: () => openAll(true) }}>
            No photos here match this filter.
          </Empty>
        {:else if subfolders.length}
          <p class="note">No loose photos in this folder.</p>
        {:else if scanning}
          <Empty Icon={Images}>Indexing the library</Empty>
        {:else if !photosLoading}
          <Empty Icon={Images}>No photos in this folder.</Empty>
        {/if}
      {/if}
    </div>
    {#if strip.on && folderId !== null && importing.open === null}
      <Strip bind:this={stripBar} ondupe={(list) => void duplicate(list)} onview={viewStrip} onadd={addPicked} onleave={toggleStrip} />
    {/if}
  </main>
</div>

{#snippet cullStrip()}
  {#if viewing}<CullStrip list={viewing.list} at={viewing.at} many={viewing.many} onshow={(i) => (flushMove(), viewTo(i))} onmark={mark} onall={markAll} onremove={takeOff} />{/if}
{/snippet}

{#if slotOpen}
  <Editor bind:this={editor} photos={[slotOpen.photo]} index={0} onmove={() => {}} onclose={closeSlot} onsaved={editSaved} ondupe={dupeEdited} version={serverVersion} preview={slotOpen.preview} />
{:else if onLayout}
  <LayoutPage onadd={pickMore} onedit={editSlot} onleave={leavePhoto} ondelete={deleteLayout} />
{:else if editing !== null && editPhotos[editing]}
  <Editor
    bind:this={editor}
    photos={editPhotos}
    index={editing}
    onmove={(i) => (editing = i)}
    onclose={closeEdit}
    onsaved={editSaved}
    ondupe={dupeEdited}
    version={serverVersion}
  />
{:else if compare}
  <Compare
    photos={compare.list}
    start={compare.start}
    onclose={closeCompare}
    ondecide={decideFrame}
    canUndo={undoStack.length > 0}
    onundo={undo}
  />
{:else if viewing && viewed}
  <Loupe
    oncompare={compareNext}
    onedit={editViewed}
    photos={frames.map((e) => e.cell)}
    index={frames.indexOf(viewed)}
    onmove={viewFrame}
    onclose={() => (viewing = null)}
    ondecide={(patch, advance) => {
      flushMove();
      decideViewed(patch, advance);
    }}
    canUndo={undoStack.length > 0}
    onundo={undo}
    onturn={(dir) => {
      flushMove();
      turnPhotos(inHand.map((e) => e.one), dir);
    }}
    doubleTap={settings.double_tap}
    foot={infoRoom}
    {info}
    oninfo={toggleInfo}
    onkeywords={infoKeywords}
    decision={shared(inHand.map((e) => e.cell))}
    strip={viewing.film ? cullStrip : undefined}
    onwords={() => keywordsFor(inHand)}
    ondupe={() => void duplicate(inHand.map((e) => e.one))}
    onexport={() => exportThese(inHand)}
  />
{:else if loupe !== null && shown[loupe]}
  <Loupe
    oncompare={compareNext}
    onedit={() => openEdit(loupe)}
    photos={shown}
    index={loupe}
    onmove={movePhoto}
    onclose={closePhoto}
    ondecide={(patch, advance) => {
      flushMove(); // a press during the wait belongs to the next photo
      if (loupe !== null) decide(loupe, patch, advance);
    }}
    canUndo={undoStack.length > 0}
    onundo={undo}
    onturn={(dir) => {
      flushMove();
      if (loupe !== null && shown[loupe]) turnPhotos([toEdit(shown[loupe])], dir);
    }}
    doubleTap={settings.double_tap}
    foot={infoRoom}
    {info}
    oninfo={toggleInfo}
    onkeywords={infoKeywords}
    onwords={() => loupe !== null && keywordsFor([kept(shown[loupe])])}
    ondupe={() => (flushMove(), loupe !== null && void duplicate([toEdit(shown[loupe])]))}
    onexport={() => loupe !== null && exportThese([kept(shown[loupe])])}
  />
{/if}

{#if menu && menuItems.length}<ContextMenu x={menu.x} y={menu.y} items={menuItems} onclose={() => (menu = null)} />{/if}

<!-- Over the grid and the photo view alike. -->
{#if infoShown}
  <InfoBar
    bind:this={infoBar}
    photo={infoPhoto}
    files={viewed ? viewed.files : infoPhoto ? stackFiles(infoPhoto) : []}
    dupe={dupeInfo}
    near={infoNear}
    onnext={infoStep}
    marked={loupe !== null || !!viewing}
    open={info}
    ontoggle={toggleInfo}
    bind:room={infoRoom}
    bind:settledRoom={infoSettled}
  />
{/if}

{#if layouts.sizing}<PageSize {existing} onmake={makeLayout} onopen={(id) => ((layouts.sizing = null), goTo(layoutHash(id)))} oncancel={() => (layouts.sizing = null)} />{/if}
<ExportLayout onsaved={(files) => (delivery.tell(files.map((f) => f.split('/').at(-1)).join(', '), 'Saved in the layouts folder'), pollSoon())} />

<PositionLine at={position} start={foldersW} end={crumbs.length ? 0 : tabEdge} />
<WorkingLine />

<svelte:window onkeydown={onGridKey} />

<AddLibrary bind:this={addLibrary} onrestoring={pollSoon} />
{#if libraries.opening}<Opening name={libraries.opening} />{/if}
<SettingsDialog
  bind:this={settingsDialog}
  onadd={(library, marks) => addLibrary?.show(library, marks)}
  onchange={(s) => {
    const reorder = s.order !== settings.order;
    settings = s;
    if (reorder) reloadPhotos();
    setTimeout(poll, 300); // including a folder again rescans it
  }}
/>
<ExportDialog bind:this={exportDialog} />
<Notices
  {away}
  {renamed}
  {restoring}
  browsing={editing === null && loupe === null && !viewing && !compare}
  editing={editing !== null || slotOpen !== null}
  path={crumbs.length > 0}
  onread={pollSoon}
  onmoved={(a) => void addLibrary?.lookFor(a)}
/>
<ImportDialog {libraryName} onshow={(id) => goTo(`#/f/${id}`)} />
<ExcludeDialog bind:this={excludeDialog} onconfirm={exclude} />
<KeywordsSheet bind:this={keywordsSheet} onchanged={keywordChanged} />
<FindSheet
  bind:this={findSheet}
  {filter}
  {photos}
  {judge}
  shown={shown.length}
  onchange={(f) => void setFilter(f)}
/>

<KeywordList
  bind:this={keywordList}
  current={filter.keyword}
  onpick={(k) => {
    const { keyword: _, ...rest } = filter;
    void setFilter(k ? { ...rest, keyword: k } : rest);
  }}
  onrenamed={keywordRenamed}
  ondeleted={keywordDeleted}
/>

<style>
  .app {
    height: 100%;
    display: grid;
    /* minmax(0, 1fr), not 1fr: a plain 1fr column will not shrink below
       its content's width, so 512 px thumbnails pushed the page wider than
       a phone screen. */
    grid-template-columns: var(--folders-w) minmax(0, 1fr);
    /* The bar's row includes the status bar's height in a home-screen app.
       The bar itself is fixed (TopBar.svelte); the row holds its place. */
    grid-template-rows: calc(var(--head-h) + env(safe-area-inset-top)) minmax(0, 1fr);
    /* Room for the bottom bar (InfoBar), which is fixed there. */
    box-sizing: border-box;
    padding-bottom: var(--foot);
    grid-template-areas:
      'bar bar'
      'folders stage';
  }
  .folders {
    grid-area: folders;
    position: relative;
    min-height: 0;
    border-right: var(--hairline);
  }
  /* The neutral gray of the grid beside it, and no shade of its own: the
     head's shadow falls across both alike. */
  .folders .list {
    --under: var(--stage);
    height: 100%;
    overflow-y: auto;
    background: var(--stage);
  }
  .resizing {
    cursor: col-resize;
    user-select: none;
    -webkit-user-select: none;
  }
  /* Select mode's header: a row of the filter deck. */
  .lone {
    flex: none;
    position: relative;
    z-index: 1;
    color: var(--fg);
  }
  /* A wide window has it over the photos' side. */
  .folders .lone {
    display: none;
  }
  .selecthead {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 2px 8px 2px 4px;
    border-bottom: 1px solid var(--line);
    color: var(--fg);
  }
  .selecthead .leave {
    display: grid;
    place-items: center;
    flex: none;
    width: 44px;
    height: 42px;
    padding: 0;
  }
  /* Nothing on the strip: the way out is lit. */
  .leave.lit {
    color: var(--accent);
  }
  .leave.lit > :global(svg) {
    filter: drop-shadow(0 0 3px var(--accent)) drop-shadow(0 0 7px color-mix(in srgb, var(--accent) 60%, transparent));
  }
  /* The way back: a key whose chevron is lit. */
  .selecthead .to-layout {
    flex: none;
    display: flex;
    align-items: center;
    gap: 4px;
    height: 38px;
    margin: 8px 10px 8px 4px;
    padding: 0 14px 0 8px;
    font-weight: 600;
    white-space: nowrap;
  }
  .selecthead .count {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* In the middle of the row's right half; a long name reaches left, up to the key. */
  .selecthead .into {
    flex: 0 1 auto;
    min-width: 50%;
    margin-left: auto;
    text-align: center;
  }
  .selecthead .all {
    flex: none;
    height: 42px;
    padding: 0 10px;
    color: var(--accent);
    font-weight: 600;
  }
  .selecthead .all:disabled {
    color: var(--fg-dim);
    opacity: 0.6;
  }
  .stage {
    grid-area: stage;
    display: flex;
    flex-direction: column;
    min-height: 0;
    background: var(--stage);
    color: var(--stage-fg);
  }
  .scroller {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    /* A layer of its own, so Safari's scroll bar lies over all that scrolls.
       Without it, what has a z-index in here (the filter rows, the grid's
       cells) is stacked with the page's layers, above the bar. */
    isolation: isolate;
  }
  .note {
    padding: var(--pad);
    margin: 0;
    color: var(--fg-dim);
  }
  .stage .note {
    color: var(--stage-fg);
    opacity: 0.7;
  }
  /* "Search all photos" after an empty result (0.11.0). */
  /* Phones: one column at a time. The folder list, or the grid with its
     breadcrumbs over it. */
  @media (max-width: 720px) {
    .app {
      grid-template-columns: minmax(0, 1fr);
      grid-template-areas:
        'bar'
        'stage';
    }
    .folders {
      grid-area: stage;
      display: flex;
      flex-direction: column;
      border-right: none;
    }
    .folders .list {
      flex: 1;
      min-height: 0;
    }
    .folders .lone {
      display: block;
    }
    .divider {
      display: none;
    }
    .stage {
      display: none;
    }
    .has-folder .folders {
      display: none;
    }
    .has-folder .stage {
      display: flex;
    }
  }
</style>
